use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub public_base_url: String,
    pub frontend_dir: Option<PathBuf>,
    pub serv: ServConfig,
    pub judge: JudgeConfig,
    pub kite: KiteConfig,
    pub github_token: Option<String>,
    pub operator_token: Option<String>,
    pub allow_medium_assurance: bool,
    pub allow_fixture_release: bool,
    pub serv_daily_budget_usd: f64,
}

#[derive(Clone, Debug)]
pub struct ServConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub model: String,
    /// SERV Graph Sharding verification graph (`gr_...`). When set (and
    /// `graph_mode` is not `off`), `judge` calls `/v1/responses` with this id
    /// as the model first and falls back to the v2 chat path on any error.
    pub graph_verification_id: Option<String>,
    /// SERV Graph Sharding policy graph (`gr_...`). Advisory only: the Rust
    /// `decide()` gate stays final. See `serv::policy_gate`.
    pub graph_policy_id: Option<String>,
    /// `off` | `v3` | `auto` (default `auto`). `off` forces the v2 path.
    pub graph_mode: String,
}

impl ServConfig {
    pub fn is_live(&self) -> bool {
        self.api_key.as_deref().map(|k| !k.trim().is_empty()).unwrap_or(false)
    }

    pub fn verification_graph(&self) -> Option<&str> {
        self.graph_verification_id
            .as_deref()
            .filter(|id| id.starts_with("gr_") && !id.trim().is_empty())
    }

    pub fn policy_graph(&self) -> Option<&str> {
        self.graph_policy_id
            .as_deref()
            .filter(|id| id.starts_with("gr_") && !id.trim().is_empty())
    }

    pub fn graph_enabled(&self) -> bool {
        self.is_live()
            && self.verification_graph().is_some()
            && self.graph_mode.trim() != "off"
    }

    /// True for both the v2 live path and the v3 graph path. Assurance and
    /// release policy treat both as a real SERV verdict.
    pub fn is_serv_live_engine(engine: &str) -> bool {
        matches!(engine, "serv_live" | "serv_graph_live")
    }
}

/// Cheap single-model second-opinion judge (OpenAI-compatible chat API).
/// Defaults target FortyTwo Network; point JUDGE_BASE_URL/JUDGE_MODEL at
/// Nebius TokenFactory, NEAR AI, or Ollama Cloud to switch providers.
#[derive(Clone, Debug)]
pub struct JudgeConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub model: String,
    pub daily_budget_usd: f64,
}

impl JudgeConfig {
    pub fn is_live(&self) -> bool {
        self.api_key.as_deref().map(|k| !k.trim().is_empty()).unwrap_or(false)
    }

    pub fn provider_label(&self) -> String {
        if self.base_url.contains("fortytwo") {
            "fortytwo".to_string()
        } else if self.base_url.contains("near.ai") {
            "near-ai".to_string()
        } else if self.base_url.contains("nebius") {
            "nebius".to_string()
        } else if self.base_url.contains("ollama") {
            "ollama".to_string()
        } else {
            "judge-api".to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KiteMode {
    Passport,
    Ledger,
}

#[derive(Clone, Debug)]
pub struct KiteConfig {
    pub mode: KiteMode,
    pub chain: String,
    pub payee: Option<String>,
    pub payout_command: Option<String>,
    pub status_command: Option<String>,
    /// Adapter script that buys paid evidence through a Kite Passport
    /// spending session (`scripts/kite_evidence.sh`). Without it — or
    /// without a per-milestone session attached — paid evidence nodes are
    /// labeled unconfigured and never spend.
    pub verification_command: Option<String>,
    /// Optional server-default verification session id. Per-milestone
    /// sessions attached via the API take precedence.
    pub verification_session_id: Option<String>,
    /// Directory where paid-evidence artifacts (rendered text, screenshots)
    /// are written by the adapter and read back by the backend.
    pub evidence_dir: PathBuf,
}

impl KiteConfig {
    pub fn label(&self) -> &'static str {
        match self.mode {
            KiteMode::Passport => "kite_passport",
            KiteMode::Ledger => "ledger",
        }
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_opt(key: &str) -> Option<String> {
    match std::env::var(key) {
        Ok(v) if !v.trim().is_empty() => Some(v),
        _ => None,
    }
}

fn env_bool(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(v) => matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"),
        Err(_) => default,
    }
}

impl Config {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let kite_requested = env_or("KITE_MODE", "ledger").to_ascii_lowercase();
        let kite_mode = if kite_requested == "passport" {
            KiteMode::Passport
        } else {
            KiteMode::Ledger
        };

        let frontend_dir = env_opt("FRONTEND_DIR").map(PathBuf::from);

        Self {
            bind_addr: env_or("BIND_ADDR", "0.0.0.0:8080"),
            database_url: env_or("DATABASE_URL", "sqlite://data/tranche.db?mode=rwc"),
            database_max_connections: env_or("DATABASE_MAX_CONNECTIONS", "5")
                .parse()
                .unwrap_or(5),
            public_base_url: env_or("PUBLIC_BASE_URL", "http://localhost:8080")
                .trim_end_matches('/')
                .to_string(),
            frontend_dir,
            serv: ServConfig {
                api_key: env_opt("SERV_API_KEY"),
                base_url: env_or("SERV_BASE_URL", "https://inference-api.openserv.ai/v1")
                    .trim_end_matches('/')
                    .to_string(),
                model: env_or("SERV_MODEL", "gpt-5.4-mini"),
                graph_verification_id: env_opt("SERV_GRAPH_VERIFICATION_ID"),
                graph_policy_id: env_opt("SERV_GRAPH_POLICY_ID"),
                graph_mode: env_or("SERV_GRAPH_MODE", "auto").to_ascii_lowercase(),
            },
            judge: JudgeConfig {
                api_key: env_opt("JUDGE_API_KEY").or_else(|| env_opt("FORTYTWO_API_KEY")),
                base_url: env_or("JUDGE_BASE_URL", "https://api.fortytwo.network/v1")
                    .trim_end_matches('/')
                    .to_string(),
                model: env_or("JUDGE_MODEL", "deepseek/deepseek-v4.1-flash-1017"),
                daily_budget_usd: env_or("JUDGE_DAILY_BUDGET_USD", "1.0")
                    .parse()
                    .unwrap_or(1.0),
            },
            kite: KiteConfig {
                mode: kite_mode,
                chain: env_or("KITE_CHAIN", "base"),
                payee: env_opt("KITE_PAYEE"),
                payout_command: env_opt("KITE_PAYOUT_COMMAND"),
                status_command: env_opt("KITE_STATUS_COMMAND"),
                verification_command: env_opt("KITE_VERIFICATION_COMMAND"),
                verification_session_id: env_opt("KITE_VERIFICATION_SESSION_ID"),
                evidence_dir: PathBuf::from(env_or("EVIDENCE_DIR", "data/evidence")),
            },
            github_token: env_opt("GITHUB_TOKEN"),
            operator_token: env_opt("OPERATOR_TOKEN"),
            allow_medium_assurance: env_bool("ALLOW_MEDIUM_ASSURANCE", true),
            allow_fixture_release: env_bool("ALLOW_FIXTURE_RELEASE", false),
            serv_daily_budget_usd: env_or("SERV_DAILY_BUDGET_USD", "2.0")
                .parse()
                .unwrap_or(2.0),
        }
    }

    pub fn engine_report(&self) -> serde_json::Value {
        serde_json::json!({
            "serv": if self.serv.is_live() { "live" } else { "unconfigured" },
            "serv_model": self.serv.model,
            "serv_graph_verification": self.serv.verification_graph().map(|s| s.to_string()),
            "serv_graph_policy": self.serv.policy_graph().map(|s| s.to_string()),
            "serv_graph_mode": if self.serv.graph_enabled() { "v3" } else if self.serv.is_live() { "v2" } else { "off" },
            "judge": if self.judge.is_live() { "live_api" } else { "unconfigured" },
            "judge_model": self.judge.model,
            "judge_provider": if self.judge.is_live() { Some(self.judge.provider_label()) } else { None },
            "payment_rail": self.kite.label(),
            "kite_verification": if self.kite.verification_command.is_some() { "live_api" } else { "unconfigured" },
            "kite_verification_session_env": self.kite.verification_session_id.is_some(),
            "assurance_policy": {
                "medium_may_release": self.allow_medium_assurance,
                "fixture_may_release": self.allow_fixture_release
            }
        })
    }
}
