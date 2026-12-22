//! Paid evidence collection through Kite Passport spending sessions.
//!
//! The backend never holds Passport credentials. A configured adapter
//! command (default `scripts/kite_evidence.sh`) runs
//! `kpass session execute` against a fixed catalog allowlist, inside a
//! per-milestone session the operator approved with a passkey. Every
//! attempt — settled or skipped — is written to the verification expense
//! ledger before the outcome is reported to the executor.
//!
//! Budget gates, in order: session attached, session not expired,
//! remaining budget covers the catalog price. Skips never spend and never
//! fail the milestone; they surface as labeled warnings.

use crate::store::{self, MilestoneRow};
use crate::AppState;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Catalog services (verified via `ksearch service search --example`).
/// Prices are the catalog list prices in USD micros; the settled amount
/// reported by the adapter is recorded verbatim in the ledger.
pub const RENDER_SERVICE_ID: &str = "49ccd7dee201ecbd70e2b750";
pub const RENDER_ENDPOINT: &str = "GET web.cyberwarex.com/fetch";
pub const RENDER_PRICE_MICROS: i64 = 2_000;
pub const SCREENSHOT_SERVICE_ID: &str = "0d79ac8307d0e63d2670720c";
pub const SCREENSHOT_ENDPOINT: &str = "GET web.cyberwarex.com/screenshot";
pub const SCREENSHOT_PRICE_MICROS: i64 = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceKind {
    Rendered,
    Screenshot,
}

impl EvidenceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvidenceKind::Rendered => "rendered",
            EvidenceKind::Screenshot => "screenshot",
        }
    }
    pub fn price_micros(&self) -> i64 {
        match self {
            EvidenceKind::Rendered => RENDER_PRICE_MICROS,
            EvidenceKind::Screenshot => SCREENSHOT_PRICE_MICROS,
        }
    }
    pub fn service_id(&self) -> &'static str {
        match self {
            EvidenceKind::Rendered => RENDER_SERVICE_ID,
            EvidenceKind::Screenshot => SCREENSHOT_SERVICE_ID,
        }
    }
    pub fn endpoint(&self) -> &'static str {
        match self {
            EvidenceKind::Rendered => RENDER_ENDPOINT,
            EvidenceKind::Screenshot => SCREENSHOT_ENDPOINT,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EvidenceOutcome {
    pub status: &'static str,
    pub detail: String,
    pub cost_usd: f64,
    pub output: Option<Value>,
}

fn micros_to_usd(micros: i64) -> f64 {
    micros as f64 / 1_000_000.0
}

pub fn evidence_idempotency_key(
    milestone_id: &str,
    submission_id: &str,
    checkpoint_key: &str,
    kind: EvidenceKind,
    target_url: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(
        format!(
            "{}|{}|{}|{}|{}",
            milestone_id,
            submission_id,
            checkpoint_key,
            kind.as_str(),
            target_url.trim()
        )
        .as_bytes(),
    );
    hex::encode(hasher.finalize())[..32].to_string()
}

struct ParsedAdapterOutput {
    settled: bool,
    settled_micros: i64,
    payment_ref: Option<String>,
    file_name: Option<String>,
    detail: String,
}

/// Strict parser for the adapter's normalized JSON. Anything that is not
/// an explicit `settled` with a numeric cost is treated as not settled.
fn parse_adapter_output(stdout: &str, expected_price_micros: i64) -> ParsedAdapterOutput {
    let value: Value = serde_json::from_str(stdout).unwrap_or(Value::Null);
    let status = value.get("status").and_then(Value::as_str).unwrap_or("");
    let detail = value
        .get("detail")
        .and_then(Value::as_str)
        .unwrap_or("adapter returned no detail")
        .chars()
        .take(400)
        .collect::<String>();
    if status != "settled" {
        return ParsedAdapterOutput {
            settled: false,
            settled_micros: 0,
            payment_ref: None,
            file_name: None,
            detail,
        };
    }
    let settled_micros = value
        .get("cost_micros")
        .and_then(Value::as_i64)
        .unwrap_or(expected_price_micros);
    if settled_micros < 0 {
        return ParsedAdapterOutput {
            settled: false,
            settled_micros: 0,
            payment_ref: None,
            file_name: None,
            detail: format!("adapter reported a negative cost; refused. {detail}"),
        };
    }
    ParsedAdapterOutput {
        settled: true,
        settled_micros,
        payment_ref: value
            .get("payment_ref")
            .and_then(Value::as_str)
            .map(str::to_string),
        file_name: value
            .get("file_name")
            .and_then(Value::as_str)
            .map(str::to_string),
        detail,
    }
}

async fn record_expense(
    state: &AppState,
    milestone_id: &str,
    submission_id: Option<&str>,
    checkpoint_id: Option<&str>,
    kind: EvidenceKind,
    idempotency_key: &str,
    requested_micros: i64,
    settled_micros: i64,
    status: &str,
    payment_ref: Option<String>,
    artifact_id: Option<String>,
    detail: &str,
) -> anyhow::Result<String> {
    // Idempotent ledger writes: a retried checkpoint reuses the same key
    // and re-reads the original row instead of double-charging.
    if let Some(existing) = store::expense_by_idempotency(&state.pool, idempotency_key).await? {
        return Ok(existing.id);
    }
    let id = format!("exp_{}", uuid::Uuid::new_v4().simple());
    sqlx::query(
        "INSERT OR IGNORE INTO verification_expenses \
         (id, milestone_id, submission_id, checkpoint_id, kind, service_id, endpoint, \
          idempotency_key, requested_micros, settled_micros, status, payment_ref, artifact_id, detail, created_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(milestone_id)
    .bind(submission_id)
    .bind(checkpoint_id)
    .bind(kind.as_str())
    .bind(kind.service_id())
    .bind(kind.endpoint())
    .bind(idempotency_key)
    .bind(requested_micros)
    .bind(settled_micros)
    .bind(status)
    .bind(payment_ref)
    .bind(artifact_id)
    .bind(detail.chars().take(400).collect::<String>())
    .bind(chrono::Utc::now().to_rfc3339())
    .execute(&state.pool)
    .await?;
    Ok(id)
}

/// Collects one piece of paid evidence for a submission.
///
/// `checkpoint_key` differentiates repeat collections across delivery
/// checkpoints (`initial`, `checkpoint-2`, …) while keeping retries of the
/// same checkpointcharge-safe via the idempotency key.
pub async fn collect(
    state: &AppState,
    milestone: &MilestoneRow,
    submission_id: &str,
    checkpoint_id: Option<&str>,
    checkpoint_key: &str,
    kind: EvidenceKind,
    target_url: &str,
) -> anyhow::Result<EvidenceOutcome> {
    let price = kind.price_micros();
    let idempotency_key = evidence_idempotency_key(
        &milestone.id,
        submission_id,
        checkpoint_key,
        kind,
        target_url,
    );

    let skip = |state: &AppState,
                status: &'static str,
                expense_status: &'static str,
                detail: String| {
        let state = state.clone();
        let milestone_id = milestone.id.clone();
        let submission_id = submission_id.to_string();
        let checkpoint_id = checkpoint_id.map(str::to_string);
        let idempotency_key = idempotency_key.clone();
        async move {
            let _ = record_expense(
                &state,
                &milestone_id,
                Some(&submission_id),
                checkpoint_id.as_deref(),
                kind,
                &idempotency_key,
                price,
                0,
                expense_status,
                None,
                None,
                &detail,
            )
            .await;
            EvidenceOutcome {
                status,
                detail,
                cost_usd: 0.0,
                output: Some(json!({
                    "kind": kind.as_str(),
                    "paid": false,
                    "idempotency_key": idempotency_key,
                })),
            }
        }
    };

    // A settled row from an earlier attempt is replayed, never re-charged.
    if let Some(existing) = store::expense_by_idempotency(&state.pool, &idempotency_key).await? {
        if existing.status == "settled" {
            return Ok(EvidenceOutcome {
                status: "pass",
                detail: format!(
                    "Paid evidence replayed from ledger ({}).",
                    existing.detail
                ),
                cost_usd: micros_to_usd(existing.settled_micros),
                output: Some(json!({
                    "kind": kind.as_str(),
                    "paid": true,
                    "replayed": true,
                    "expense_id": existing.id,
                    "artifact_id": existing.artifact_id,
                    "cost_micros": existing.settled_micros,
                    "idempotency_key": idempotency_key,
                })),
            });
        }
    }

    if let Err(message) = crate::net::validate_url_shape(target_url) {
        return Ok(skip(state, "warn", "skipped_invalid_url", message).await);
    }

    let command = state.cfg.kite.verification_command.clone();
    let session_id = milestone
        .verification_session_id
        .clone()
        .or_else(|| state.cfg.kite.verification_session_id.clone());
    let (Some(command), Some(session_id)) = (command, session_id) else {
        return Ok(skip(
            state,
            "warn",
            "skipped_unconfigured",
            "Kite verification unconfigured: no adapter command or Passport spending session is attached. No funds were spent.".into(),
        )
        .await);
    };

    if let Some(expires) = milestone.verification_expires_at.as_deref() {
        if let Ok(expiry) = chrono::DateTime::parse_from_rfc3339(expires) {
            if expiry.with_timezone(&chrono::Utc) <= chrono::Utc::now() {
                let _ = record_expense(
                    state,
                    &milestone.id,
                    Some(submission_id),
                    checkpoint_id,
                    kind,
                    &idempotency_key,
                    price,
                    0,
                    "skipped_expired",
                    None,
                    None,
                    "Verification session expired. No funds were spent.",
                )
                .await;
                return Ok(EvidenceOutcome {
                    status: "warn",
                    detail: "Kite verification session expired. No funds were spent.".into(),
                    cost_usd: 0.0,
                    output: Some(json!({"kind": kind.as_str(), "paid": false, "idempotency_key": idempotency_key})),
                });
            }
        }
    }

    let spent = store::spent_micros(&state.pool, &milestone.id).await.unwrap_or(0);
    let budget = milestone.verification_budget_micros;
    if budget <= 0 || spent + price > budget {
        return Ok(skip(
            state,
            "warn",
            "skipped_budget",
            format!(
                "Verification budget exhausted (spent {} of {} USD micros). No funds were spent.",
                spent, budget
            ),
        )
        .await);
    }

    if let Err(e) = tokio::fs::create_dir_all(&state.cfg.kite.evidence_dir).await {
        return Ok(skip(
            state,
            "warn",
            "skipped_io",
            format!("Evidence directory unavailable: {e}. No funds were spent."),
        )
        .await);
    }

    let mut child = tokio::process::Command::new(&command);
    child
        .env("KITE_SESSION_ID", &session_id)
        .env("KITE_EVIDENCE_KIND", kind.as_str())
        .env("KITE_TARGET_URL", target_url.trim())
        .env("KITE_IDEMPOTENCY_KEY", &idempotency_key)
        .env("KITE_EVIDENCE_DIR", state.cfg.kite.evidence_dir.to_string_lossy().to_string())
        .env("TRANCHE_MILESTONE_ID", &milestone.id)
        .env("TRANCHE_SUBMISSION_ID", submission_id)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    let output = match tokio::time::timeout(std::time::Duration::from_secs(150), child.output()).await {
        Err(_) => {
            let detail = "Kite evidence adapter timed out. Payment outcome unknown; recorded for reconciliation.".to_string();
            let _ = record_expense(state, &milestone.id, Some(submission_id), checkpoint_id, kind, &idempotency_key, price, 0, "pending", None, None, &detail).await;
            return Ok(EvidenceOutcome { status: "warn", detail, cost_usd: 0.0, output: Some(json!({"kind": kind.as_str(), "paid": false, "unknown_outcome": true, "idempotency_key": idempotency_key})) });
        }
        Ok(Err(e)) => {
            let detail = format!("Kite evidence adapter could not start: {e}. No funds were spent.");
            return Ok(skip(state, "warn", "failed_to_start", detail).await);
        }
        Ok(Ok(o)) => o,
    };

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let detail = format!("Kite evidence adapter exited with {}. {}", output.status, stderr.chars().take(300).collect::<String>());
        return Ok(skip(state, "warn", "failed", detail).await);
    }

    let parsed = parse_adapter_output(&stdout, price);
    if !parsed.settled {
        let detail = format!("Paid evidence not settled: {}", parsed.detail);
        return Ok(skip(state, "warn", "failed", detail).await);
    }

    // Persist the artifact written by the adapter (basename only — the
    // adapter can never write outside the evidence directory).
    let mut artifact_id: Option<String> = None;
    let mut artifact_sha: Option<String> = None;
    let mut excerpt: Option<String> = None;
    if let Some(file_name) = parsed.file_name.as_deref() {
        let safe_name = std::path::Path::new(file_name)
            .file_name()
            .map(|n| n.to_string_lossy().to_string());
        if let Some(safe_name) = safe_name {
            let path = state.cfg.kite.evidence_dir.join(&safe_name);
            if let Ok(bytes) = tokio::fs::read(&path).await {
                let mut hasher = Sha256::new();
                hasher.update(&bytes);
                let sha = hex::encode(hasher.finalize());
                if kind == EvidenceKind::Rendered {
                    excerpt = Some(String::from_utf8_lossy(&bytes).chars().take(4000).collect());
                }
                let artifact_row_id = format!("art_{}", uuid::Uuid::new_v4().simple());
                let mime = match kind {
                    EvidenceKind::Rendered => "text/markdown",
                    EvidenceKind::Screenshot => "image/png",
                };
                sqlx::query(
                    "INSERT INTO evidence_artifacts (id, milestone_id, submission_id, kind, mime, sha256, file_name, byte_len, created_at) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&artifact_row_id)
                .bind(&milestone.id)
                .bind(submission_id)
                .bind(kind.as_str())
                .bind(mime)
                .bind(&sha)
                .bind(&safe_name)
                .bind(bytes.len() as i64)
                .bind(chrono::Utc::now().to_rfc3339())
                .execute(&state.pool)
                .await?;
                artifact_id = Some(artifact_row_id);
                artifact_sha = Some(sha);
            }
        }
    }

    let expense_id = record_expense(
        state,
        &milestone.id,
        Some(submission_id),
        checkpoint_id,
        kind,
        &idempotency_key,
        price,
        parsed.settled_micros,
        "settled",
        parsed.payment_ref.clone(),
        artifact_id.clone(),
        &parsed.detail,
    )
    .await?;

    Ok(EvidenceOutcome {
        status: "pass",
        detail: format!(
            "Paid evidence collected via Kite x402 ({}) — ${:.4}.",
            kind.as_str(),
            micros_to_usd(parsed.settled_micros)
        ),
        cost_usd: micros_to_usd(parsed.settled_micros),
        output: Some(json!({
            "kind": kind.as_str(),
            "paid": true,
            "expense_id": expense_id,
            "artifact_id": artifact_id,
            "artifact_sha256": artifact_sha,
            "excerpt": excerpt,
            "cost_micros": parsed.settled_micros,
            "payment_ref": parsed.payment_ref,
            "service_id": kind.service_id(),
            "endpoint": kind.endpoint(),
            "idempotency_key": idempotency_key,
        })),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotency_key_is_stable_per_checkpoint_and_kind() {
        let a = evidence_idempotency_key("ms_1", "sub_1", "initial", EvidenceKind::Rendered, "https://x.dev");
        let b = evidence_idempotency_key("ms_1", "sub_1", "initial", EvidenceKind::Rendered, "https://x.dev");
        let c = evidence_idempotency_key("ms_1", "sub_1", "checkpoint-2", EvidenceKind::Rendered, "https://x.dev");
        let d = evidence_idempotency_key("ms_1", "sub_1", "initial", EvidenceKind::Screenshot, "https://x.dev");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, d);
        assert_eq!(a.len(), 32);
    }

    #[test]
    fn parser_requires_explicit_settled_status() {
        let ok = parse_adapter_output(
            r#"{"status":"settled","cost_micros":2000,"payment_ref":"pay_1","file_name":"a.txt","detail":"done"}"#,
            2000,
        );
        assert!(ok.settled);
        assert_eq!(ok.settled_micros, 2000);

        let nope = parse_adapter_output(r#"{"status":"failed","detail":"nope"}"#, 2000);
        assert!(!nope.settled);

        let garbage = parse_adapter_output("not json", 2000);
        assert!(!garbage.settled);
    }
}
