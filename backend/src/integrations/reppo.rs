use crate::config::{ReppoConfig, ReppoMode};
use crate::domain::ReppoVerdict;
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;

pub const EVAL_COST_USD: f64 = 0.22; // 440 prepaid credits per evaluation

const POLL_INTERVAL: Duration = Duration::from_secs(4);
const MAX_POLLS: u32 = 45; // ~180s, above the documented 30-90s settle window

/// Pure gate: returns Some(reason) when a live eval must NOT be spent on
/// (below the amount threshold or over the daily budget), None to run live.
pub fn live_gate(
    cfg: &ReppoConfig,
    amount_cents: i64,
    live_evals_last_day: i64,
) -> Option<String> {
    if amount_cents < cfg.live_min_amount_cents {
        return Some(format!(
            "Live Reppo skipped: tranche is below the ${:.2} live-verification threshold. Sandbox advisory only; assurance stays medium.",
            cfg.live_min_amount_cents as f64 / 100.0
        ));
    }
    if live_evals_last_day as f64 * EVAL_COST_USD >= cfg.daily_budget_usd {
        return Some(format!(
            "Live Reppo skipped: daily budget of ${:.2} reached. Sandbox advisory only until the window resets.",
            cfg.daily_budget_usd
        ));
    }
    None
}

pub async fn evaluate(
    cfg: &ReppoConfig,
    http: &Client,
    milestone_title: &str,
    criteria: &str,
    trace: &str,
    amount_cents: i64,
    live_evals_last_day: i64,
) -> ReppoVerdict {
    if cfg.is_live() {
        if let Some(reason) = live_gate(cfg, amount_cents, live_evals_last_day) {
            return ReppoVerdict::unavailable("sandbox", &reason);
        }
    }
    match cfg.mode {
        ReppoMode::Unconfigured => ReppoVerdict::unavailable(
            "unconfigured",
            "Reppo is not configured. The independent verdict is missing, so assurance is reduced.",
        ),
        ReppoMode::Sandbox => ReppoVerdict::unavailable(
            "sandbox",
            "Reppos sandbox endpoint was retired in the current API. Configure REPPO_CREDIT_TOKEN for a live independent verdict. This node is advisory only and never gates a payment.",
        ),
        ReppoMode::LiveLite => live(cfg, http, milestone_title, criteria, trace).await,
        ReppoMode::LiveApi => live_api(cfg, http, criteria, trace).await,
    }
}

fn eval_input(criteria: &str, trace: &str) -> String {
    format!(
        "You are an independent evaluator for a milestone payment. Judge the CLAIM against the evidence, not the prose style of the response.\n\nMilestone criteria:\n{criteria}\n\nEvidence bundle (JSON):\n{trace}\n\nQuestion: Does the evidence support the claim and satisfy the milestone criteria? Return a verdict on the claim."
    )
}

async fn live(
    cfg: &ReppoConfig,
    http: &Client,
    _milestone_title: &str,
    criteria: &str,
    trace: &str,
) -> ReppoVerdict {
    let Some(token) = cfg.credit_token.as_deref() else {
        return ReppoVerdict::unavailable(
            "live_lite",
            "REPPO_CREDIT_TOKEN is missing; the independent verdict cannot be requested.",
        );
    };

    let input = eval_input(criteria, trace);
    let truncated = input.chars().take(48_000).collect::<String>();
    let payload = json!({
        "taskType": "claim",
        "input": truncated,
    });

    let submit_url = format!("{}/api/v1/x402/evals", cfg.base_url);
    let response = http
        .post(&submit_url)
        .bearer_auth(token)
        .timeout(Duration::from_secs(30))
        .json(&payload)
        .send()
        .await;

    let response = match response {
        Ok(response) => response,
        Err(error) => {
            return ReppoVerdict {
                eval_id: None,
                status: "error".into(),
                score: None,
                decision: None,
                confidence: None,
                critique: Some(format!("Reppo submit failed: {error}")),
                mode: "live_lite".into(),
            }
        }
    };

    let status = response.status();
    let raw = response.text().await.unwrap_or_default();
    if !status.is_success() {
        return ReppoVerdict {
            eval_id: None,
            status: "error".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some(format!(
                "Reppo returned HTTP {status}: {}",
                raw.chars().take(300).collect::<String>()
            )),
            mode: "live_lite".into(),
        };
    }

    let submitted: Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(error) => {
            return ReppoVerdict {
                eval_id: None,
                status: "error".into(),
                score: None,
                decision: None,
                confidence: None,
                critique: Some(format!("Reppo returned invalid JSON: {error}")),
                mode: "live_lite".into(),
            }
        }
    };
    let eval_id = submitted
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let Some(eval_id) = eval_id else {
        return ReppoVerdict {
            eval_id: None,
            status: "error".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some("Reppo submit did not return an evaluation id.".into()),
            mode: "live_lite".into(),
        };
    };

    let poll_url = format!("{}/api/v1/x402/evals/{eval_id}", cfg.base_url);
    for _ in 0..MAX_POLLS {
        tokio::time::sleep(POLL_INTERVAL).await;
        let poll = http
            .get(&poll_url)
            .bearer_auth(token)
            .timeout(Duration::from_secs(30))
            .send()
            .await;
        let raw = match poll {
            Ok(response) => response.text().await.unwrap_or_default(),
            Err(_) => continue,
        };
        let Ok(value) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        let state = value
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_uppercase();
        match state.as_str() {
            "COMPLETED" => return parse_completed(&value, &eval_id, "live_lite"),
            "FAILED" => {
                return ReppoVerdict {
                    eval_id: Some(eval_id),
                    status: "failed".into(),
                    score: None,
                    decision: None,
                    confidence: None,
                    critique: Some("The evaluation failed and was not charged. Resubmit to try again.".into()),
                    mode: "live_lite".into(),
                }
            }
            _ => continue,
        }
    }

    ReppoVerdict {
        eval_id: Some(eval_id),
        status: "pending".into(),
        score: None,
        decision: None,
        confidence: None,
        critique: Some("The evaluation is still queued after ~2 minutes. It was not charged; a refresh will not recover it — resubmit to retry.".into()),
        mode: "live_lite".into(),
    }
}


/// Standard Evaluation API path (Bearer `rk_...` API key):
/// `POST /api/v1/agents/evals` then poll `GET /api/v1/agents/evals/{id}`.
/// Same 440-credit panel cost as x402 lite, funded by card top-up in the
/// Reppo console instead of a Base wallet. Per eval.reppo.xyz/agents.md.
async fn live_api(
    cfg: &ReppoConfig,
    http: &Client,
    criteria: &str,
    trace: &str,
) -> ReppoVerdict {
    let Some(key) = cfg.api_key.as_deref() else {
        return ReppoVerdict::unavailable(
            "live_api",
            "REPPO_API_KEY is missing; the independent verdict cannot be requested.",
        );
    };
    let payload = json!({
        "taskType": "claim",
        "input": eval_input(criteria, trace).chars().take(48_000).collect::<String>(),
    });
    let submit_url = format!("{}/api/v1/agents/evals", cfg.base_url);
    let response = http
        .post(&submit_url)
        .bearer_auth(key)
        .timeout(Duration::from_secs(30))
        .json(&payload)
        .send()
        .await;
    let response = match response {
        Ok(response) => response,
        Err(error) => {
            return ReppoVerdict {
                eval_id: None,
                status: "error".into(),
                score: None,
                decision: None,
                confidence: None,
                critique: Some(format!("Reppo submit failed: {error}")),
                mode: "live_api".into(),
            }
        }
    };
    let status = response.status();
    let raw = response.text().await.unwrap_or_default();
    if !status.is_success() {
        let critique = if status.as_u16() == 402 {
            "Reppo insufficient credits (402). Top up at eval.reppo.xyz/billing, or set REPPO_CREDIT_TOKEN (x402) instead.".to_string()
        } else {
            format!("Reppo returned HTTP {status}: {}", raw.chars().take(300).collect::<String>())
        };
        return ReppoVerdict {
            eval_id: None,
            status: "error".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some(critique),
            mode: "live_api".into(),
        };
    }
    let submitted: Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => {
            return ReppoVerdict {
                eval_id: None,
                status: "error".into(),
                score: None,
                decision: None,
                confidence: None,
                critique: Some("Reppo submit did not return an evaluation id.".into()),
                mode: "live_api".into(),
            }
        }
    };
    let Some(eval_id) = submitted.get("id").and_then(Value::as_str).map(str::to_string) else {
        return ReppoVerdict {
            eval_id: None,
            status: "error".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some("Reppo submit did not return an evaluation id.".into()),
            mode: "live_api".into(),
        };
    };
    let poll_url = format!("{}/api/v1/agents/evals/{eval_id}", cfg.base_url);
    for _ in 0..MAX_POLLS {
        tokio::time::sleep(POLL_INTERVAL).await;
        let poll = http.get(&poll_url).bearer_auth(key).timeout(Duration::from_secs(30)).send().await;
        let raw = match poll {
            Ok(response) => response.text().await.unwrap_or_default(),
            Err(_) => continue,
        };
        let Ok(value) = serde_json::from_str::<Value>(&raw) else { continue };
        let state = value.get("status").and_then(Value::as_str).unwrap_or("").to_ascii_uppercase();
        match state.as_str() {
            "COMPLETED" => return parse_completed(&value, &eval_id, "live_api"),
            "FAILED" => {
                return ReppoVerdict {
                    eval_id: Some(eval_id),
                    status: "failed".into(),
                    score: None,
                    decision: None,
                    confidence: None,
                    critique: Some("The evaluation failed and was not charged. Resubmit to try again.".into()),
                    mode: "live_api".into(),
                }
            }
            _ => continue,
        }
    }
    ReppoVerdict {
        eval_id: Some(eval_id),
        status: "pending".into(),
        score: None,
        decision: None,
        confidence: None,
        critique: Some("The evaluation is still queued after ~2 minutes. It was not charged; a refresh will not recover it — resubmit to retry.".into()),
        mode: "live_api".into(),
    }
}

/// One-shot poll for a previously submitted evaluation. Used by the refresh
/// endpoint when a verdict was still queued at the end of the inline window.
pub async fn poll_once(cfg: &ReppoConfig, http: &Client, eval_id: &str) -> Option<ReppoVerdict> {
    let (token, url, mode_label): (&str, String, &str) = match cfg.mode {
        ReppoMode::LiveApi => {
            let key = cfg.api_key.as_deref()?;
            (key, format!("{}/api/v1/agents/evals/{eval_id}", cfg.base_url), "live_api")
        }
        _ => {
            let token = cfg.credit_token.as_deref()?;
            (token, format!("{}/api/v1/x402/evals/{eval_id}", cfg.base_url), "live_lite")
        }
    };
    let response = http
        .get(&url)
        .bearer_auth(token)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .ok()?;
    let raw = response.text().await.ok()?;
    let value: Value = serde_json::from_str(&raw).ok()?;
    let state = value
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_uppercase();
    match state.as_str() {
        "COMPLETED" => Some(parse_completed(&value, eval_id, mode_label)),
        "FAILED" => Some(ReppoVerdict {
            eval_id: Some(eval_id.to_string()),
            status: "failed".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some("The evaluation failed and was not charged.".into()),
            mode: mode_label.to_string(),
        }),
        _ => None,
    }
}

fn parse_completed(value: &Value, eval_id: &str, mode: &str) -> ReppoVerdict {
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    let score = result
        .get("score")
        .and_then(Value::as_i64)
        .or_else(|| value.get("score").and_then(Value::as_i64));
    let decision = result
        .get("decision")
        .and_then(Value::as_str)
        .map(|d| d.to_ascii_lowercase());
    let confidence = result
        .get("confidence")
        .and_then(Value::as_str)
        .map(str::to_string);
    let route = result
        .get("route")
        .and_then(Value::as_str)
        .map(str::to_string);
    let critique = result
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            result
                .get("explain")
                .and_then(|explain| explain.get("route_reasons"))
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
        });

    ReppoVerdict {
        eval_id: Some(eval_id.to_string()),
        status: "settled".into(),
        score,
        decision: match decision.as_deref() {
            Some("accept") => Some("accept".into()),
            Some("reject") => Some("reject".into()),
            _ => match route.as_deref() {
                Some("ship") => Some("accept".into()),
                Some("block") => Some("reject".into()),
                _ => Some("revise".into()),
            },
        },
        confidence,
        critique,
        mode: mode.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg_at(min_cents: i64, budget: f64) -> ReppoConfig {
        ReppoConfig {
            mode: ReppoMode::LiveLite,
            api_key: None,
            credit_token: Some("test-token".into()),
            base_url: "https://eval.reppo.xyz".into(),
            live_min_amount_cents: min_cents,
            daily_budget_usd: budget,
        }
    }

    #[test]
    fn gate_blocks_small_tranches() {
        let cfg = cfg_at(5000, 2.0);
        assert!(live_gate(&cfg, 4999, 0).is_some());
        assert!(live_gate(&cfg, 5000, 0).is_none());
        assert!(live_gate(&cfg, 25000, 0).is_none());
    }

    #[test]
    fn gate_blocks_over_daily_budget() {
        let cfg = cfg_at(5000, 2.0);
        // 10 evals * $0.22 = $2.20 >= $2.00 cap
        assert!(live_gate(&cfg, 10000, 10).is_some());
        assert!(live_gate(&cfg, 10000, 9).is_none());
    }

    #[test]
    fn parses_completed_eval() {
        let value = json!({
            "status": "COMPLETED",
            "result": {
                "score": 82,
                "decision": "accept",
                "confidence": "high",
                "route": "ship",
                "reason": "Evidence supports the claim."
            }
        });
        let verdict = parse_completed(&value, "eval_1", "live_lite");
        assert_eq!(verdict.eval_id.as_deref(), Some("eval_1"));
        assert_eq!(verdict.score, Some(82));
        assert_eq!(verdict.decision.as_deref(), Some("accept"));
        assert!(verdict.accepted_live());
    }

    #[test]
    fn parses_agents_api_completed_eval() {
        let value = json!({
            "id": "eval_api_1",
            "status": "COMPLETED",
            "score": 82,
            "route": "ship",
            "result": {"score": 82, "decision": "accept", "confidence": "high", "route": "ship", "reason": "Evidence supports the claim."}
        });
        let verdict = parse_completed(&value, "eval_api_1", "live_api");
        assert_eq!(verdict.mode, "live_api");
        assert_eq!(verdict.score, Some(82));
        assert!(verdict.accepted_live());
    }

    #[test]
    fn block_route_maps_to_reject() {
        let value = json!({
            "status": "COMPLETED",
            "result": {"score": 12, "route": "block", "reason": "Unsupported numbers."}
        });
        let verdict = parse_completed(&value, "eval_2", "live_lite");
        assert_eq!(verdict.decision.as_deref(), Some("reject"));
        assert!(verdict.rejected());
    }
}
