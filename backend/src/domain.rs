use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneState {
    Draft,
    Open,
    Submitted,
    Verifying,
    NeedsReview,
    Released,
    Bounced,
}

impl MilestoneState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Open => "open",
            Self::Submitted => "submitted",
            Self::Verifying => "verifying",
            Self::NeedsReview => "needs_review",
            Self::Released => "released",
            Self::Bounced => "bounced",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "open" => Self::Open,
            "submitted" => Self::Submitted,
            "verifying" => Self::Verifying,
            "needs_review" => Self::NeedsReview,
            "released" => Self::Released,
            "bounced" => Self::Bounced,
            _ => Self::Draft,
        }
    }

    pub fn accepts_submission(self) -> bool {
        matches!(
            self,
            Self::Draft | Self::Open | Self::Bounced | Self::NeedsReview
        )
    }
}

impl fmt::Display for MilestoneState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Script,
    Agent,
    External,
}

impl NodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Script => "script",
            Self::Agent => "agent",
            Self::External => "external",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub kind: NodeKind,
    pub label: String,
    #[serde(default)]
    pub check: Option<String>,
    #[serde(default)]
    pub tokens: Vec<String>,
    #[serde(default)]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptanceGraph {
    pub version: u32,
    pub criteria: String,
    pub nodes: Vec<GraphNode>,
}

impl AcceptanceGraph {
    pub fn script_count(&self) -> usize {
        self.nodes.iter().filter(|n| n.kind == NodeKind::Script).count()
    }
}

/// Compiles plain-English criteria into a bounded acceptance graph.
///
/// This is deliberately deterministic: the shape of the process is code, not a
/// model output. SERV is used inside the Agent node for judgment, not for
/// deciding which checks exist. Operators can see and audit the graph before
/// any work is submitted.
pub fn compile_criteria(criteria: &str) -> AcceptanceGraph {
    compile_criteria_with(criteria, false)
}

/// `funded` graphs add paid Kite x402 evidence nodes (rendered content +
/// screenshot) before the SERV review node. They only spend when a funded
/// verification session is attached to the milestone; otherwise they report
/// as unconfigured warnings.
pub fn compile_criteria_with(criteria: &str, funded: bool) -> AcceptanceGraph {
    let lower = criteria.to_ascii_lowercase();
    let mut tokens: Vec<String> = Vec::new();

    for keyword in ["serv", "kite", "fortytwo", "dolphin"] {
        if lower.contains(keyword) {
            tokens.push(keyword.to_string());
        }
    }

    let mut nodes = vec![
        GraphNode {
            id: "repo".into(),
            kind: NodeKind::Script,
            label: "Repository resolves and is public".into(),
            check: Some("repo_public".into()),
            tokens: vec![],
            hint: None,
        },
        GraphNode {
            id: "readme".into(),
            kind: NodeKind::Script,
            label: if tokens.is_empty() {
                "README is readable".into()
            } else {
                format!(
                    "README documents {}",
                    tokens
                        .iter()
                        .map(|t| title_case(t))
                        .collect::<Vec<_>>()
                        .join(" + ")
                )
            },
            check: Some("readme_mentions".into()),
            tokens,
            hint: None,
        },
        GraphNode {
            id: "demo".into(),
            kind: NodeKind::Script,
            label: "Live demo responds".into(),
            check: Some("demo_url_live".into()),
            tokens: vec![],
            hint: None,
        },
        GraphNode {
            id: "grounded".into(),
            kind: NodeKind::Script,
            label: "Numeric claims are grounded in the README".into(),
            check: Some("claims_grounded".into()),
            tokens: vec![],
            hint: None,
        },
        GraphNode {
            id: "safety".into(),
            kind: NodeKind::Script,
            label: "Claim is free of reviewer-directed instructions".into(),
            check: Some("claim_safety".into()),
            tokens: vec![],
            hint: None,
        },
        GraphNode {
            id: "review".into(),
            kind: NodeKind::Agent,
            label: "Claim is supported by the evidence".into(),
            check: Some("criteria_review".into()),
            tokens: vec![],
            hint: Some(
                "The verdict must cite at least one concrete piece of evidence and must not accept a claim that the linked evidence does not support."
                    .into(),
            ),
        },
        GraphNode {
            id: "independent".into(),
            kind: NodeKind::External,
            label: "Independent verdict".into(),
            check: Some("judge_eval".into()),
            tokens: vec![],
            hint: None,
        },
    ];

    // Optional stricter checks recognized from the criteria text.
    if lower.contains("commit") || lower.contains("during the hackathon") {
        nodes.insert(
            1,
            GraphNode {
                id: "commit".into(),
                kind: NodeKind::Script,
                label: "Repository has a recent commit".into(),
                check: Some("repo_recent_commit".into()),
                tokens: vec![],
                hint: None,
            },
        );
    }
    if lower.contains("ci ") || lower.contains(" ci") || lower.contains("github actions") || lower.contains("checks pass") {
        nodes.insert(
            3,
            GraphNode {
                id: "ci".into(),
                kind: NodeKind::Script,
                label: "CI is green on the latest commit".into(),
                check: Some("ci_passes".into()),
                tokens: vec![],
                hint: None,
            },
        );
    }

    if funded {
        // Paid evidence runs after the free demo check and before SERV
        // judgment, so SERV sees the purchased evidence as script facts.
        let review_pos = nodes.iter().position(|n| n.id == "review").unwrap_or(nodes.len());
        nodes.insert(
            review_pos,
            GraphNode {
                id: "screenshot".into(),
                kind: NodeKind::External,
                label: "Visual evidence captured (Kite x402)".into(),
                check: Some("kite_screenshot".into()),
                tokens: vec![],
                hint: None,
            },
        );
        nodes.insert(
            review_pos,
            GraphNode {
                id: "rendered".into(),
                kind: NodeKind::External,
                label: "Demo renders meaningful content (Kite x402)".into(),
                check: Some("kite_render".into()),
                tokens: vec![],
                hint: None,
            },
        );
    }

    AcceptanceGraph {
        version: if funded { 3 } else { 2 },
        criteria: criteria.trim().to_string(),
        nodes,
    }
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Evidence {
    #[serde(default)]
    pub repo_url: String,
    #[serde(default)]
    pub demo_url: String,
    #[serde(default)]
    pub readme_url: String,
    #[serde(default)]
    pub claim: String,
}

impl Evidence {
    pub fn is_complete(&self) -> bool {
        !self.repo_url.trim().is_empty()
            && !self.demo_url.trim().is_empty()
            && self.claim.trim().len() >= 20
    }

    pub fn canonical_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Assurance {
    High,
    Medium,
    Low,
}

impl Assurance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinalDecision {
    Release,
    Review,
    Bounce,
}

impl FinalDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Release => "release",
            Self::Review => "review",
            Self::Bounce => "bounce",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServVerdict {
    pub decision: String,
    pub score: i64,
    pub summary: String,
    pub reasons: Vec<String>,
}

impl ServVerdict {
    pub fn normalized_decision(&self) -> FinalDecision {
        match self.decision.to_ascii_lowercase().as_str() {
            "accept" | "release" => FinalDecision::Release,
            "reject" | "bounce" => FinalDecision::Bounce,
            _ => FinalDecision::Review,
        }
    }
}

/// Second-opinion verdict from the independent judge provider.
/// Stored in the legacy `reppo_*` verdict columns for receipt compatibility;
/// new runs always use `mode = "judge_api"`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndependentVerdict {
    pub eval_id: Option<String>,
    pub status: String,
    pub score: Option<i64>,
    pub decision: Option<String>,
    pub confidence: Option<String>,
    pub critique: Option<String>,
    pub mode: String,
    pub cost_usd: f64,
}

impl IndependentVerdict {
    pub fn unavailable(mode: &str, reason: &str) -> Self {
        Self {
            eval_id: None,
            status: "unavailable".into(),
            score: None,
            decision: None,
            confidence: None,
            critique: Some(reason.into()),
            mode: mode.into(),
            cost_usd: 0.0,
        }
    }

    /// Legacy Reppo panel modes (pre-purge rows) plus the current judge.
    pub fn is_settled_accept(&self) -> bool {
        self.status == "settled"
            && self
                .decision
                .as_deref()
                .map(|d| d.eq_ignore_ascii_case("accept"))
                .unwrap_or(false)
    }

    pub fn is_settled_reject(&self) -> bool {
        self.status == "settled"
            && self
                .decision
                .as_deref()
                .map(|d| d.eq_ignore_ascii_case("reject"))
                .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphSummary {
    pub nodes: usize,
    pub script_nodes: usize,
    pub agent_nodes: usize,
    pub external_nodes: usize,
    pub estimated_review_cost_usd: f64,
}

impl AcceptanceGraph {
    pub fn summary(&self) -> GraphSummary {
        GraphSummary {
            nodes: self.nodes.len(),
            script_nodes: self.script_count(),
            agent_nodes: self.nodes.iter().filter(|n| n.kind == NodeKind::Agent).count(),
            external_nodes: self
                .nodes
                .iter()
                .filter(|n| n.kind == NodeKind::External)
                .count(),
            estimated_review_cost_usd: 0.0045,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_serv_and_kite_tokens() {
        let graph = compile_criteria("Public repo. README documents SERV Reasoning and Kite Passport.");
        let readme = graph.nodes.iter().find(|n| n.id == "readme").unwrap();
        assert_eq!(readme.tokens, vec!["serv", "kite"]);
        assert_eq!(graph.version, 2);
        assert!(graph.nodes.iter().any(|n| n.id == "review"));
        assert!(graph.nodes.iter().any(|n| n.id == "safety"));
    }

    #[test]
    fn funded_graph_adds_paid_evidence_before_review() {
        let graph = compile_criteria_with(
            "The repository is public. The live demo renders in a real browser across checkpoints.",
            true,
        );
        assert_eq!(graph.version, 3);
        let ids: Vec<&str> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
        let rendered = ids.iter().position(|id| *id == "rendered").unwrap();
        let shot = ids.iter().position(|id| *id == "screenshot").unwrap();
        let review = ids.iter().position(|id| *id == "review").unwrap();
        assert!(rendered < review && shot < review);
        assert_eq!(
            graph.nodes[rendered].check.as_deref(),
            Some("kite_render")
        );
        // Unfunded graphs stay v2 without paid nodes.
        let plain = compile_criteria("The repository is public. The live demo responds.");
        assert_eq!(plain.version, 2);
        assert!(!plain.nodes.iter().any(|n| n.id == "rendered"));
    }

    #[test]
    fn adds_commit_check_when_asked() {
        let graph = compile_criteria("Repository must have a commit during the hackathon and a live demo.");
        assert!(graph.nodes.iter().any(|n| n.id == "commit"));
    }

    #[test]
    fn adds_grounded_and_ci_nodes() {
        let graph = compile_criteria("The repo is public and its demo responds. CI must pass on GitHub Actions.");
        assert!(graph.nodes.iter().any(|n| n.id == "grounded" && n.check.as_deref() == Some("claims_grounded")));
        assert!(graph.nodes.iter().any(|n| n.id == "ci" && n.check.as_deref() == Some("ci_passes")));
        let base = compile_criteria("The repo is public and its demo responds.");
        assert!(base.nodes.iter().any(|n| n.id == "grounded"));
        assert!(!base.nodes.iter().any(|n| n.id == "ci"));
    }

    #[test]
    fn state_machine_accepts_revisions_after_bounce() {
        assert!(MilestoneState::Bounced.accepts_submission());
        assert!(!MilestoneState::Verifying.accepts_submission());
    }
}
