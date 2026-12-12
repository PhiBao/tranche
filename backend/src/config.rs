use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub database_url: String,
    pub database_max_connections: u32,
    pub public_base_url: String,
    pub frontend_dir: Option<PathBuf>,
    pub serv: ServConfig,
    pub reppo: ReppoConfig,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReppoMode {
    LiveLite,
    LiveApi,
    Sandbox,
    Unconfigured,
}

#[derive(Clone, Debug)]
pub struct ReppoConfig {
    pub mode: ReppoMode,
    pub api_key: Option<String>,
    pub credit_token: Option<String>,
    pub base_url: String,
    /// Only spend prepaid credits on tranches at/above this amount (cents).
    /// Smaller tranches get the labeled sandbox advisory. Default $50.
    pub live_min_amount_cents: i64,
    /// Daily Reppo spend cap (USD, last 24h). At $0.22/eval default $2.00
    /// allows ~9 live evals/day before downgrading to sandbox.
    pub daily_budget_usd: f64,
}

impl ReppoConfig {
    pub fn label(&self) -> &'static str {
        match self.mode {
            ReppoMode::LiveLite => "live_lite",
            ReppoMode::LiveApi => "live_api",
            ReppoMode::Sandbox => "sandbox",
            ReppoMode::Unconfigured => "unconfigured",
        }
    }

    pub fn is_live(&self) -> bool {
        matches!(self.mode, ReppoMode::LiveLite | ReppoMode::LiveApi)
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

        let reppo_api_key = env_opt("REPPO_API_KEY");
        let reppo_credit_token = env_opt("REPPO_CREDIT_TOKEN");
        let requested = env_or("REPPO_MODE", "auto").to_ascii_lowercase();

        let reppo_mode = match requested.as_str() {
            "live" | "live_lite" => {
                if reppo_credit_token.is_some() {
                    ReppoMode::LiveLite
                } else if reppo_api_key.is_some() {
                    ReppoMode::LiveApi
                } else {
                    ReppoMode::Sandbox
                }
            }
            "live_api" | "api" => {
                if reppo_api_key.is_some() {
                    ReppoMode::LiveApi
                } else {
                    ReppoMode::Sandbox
                }
            }
            "sandbox" => ReppoMode::Sandbox,
            "off" | "unconfigured" | "none" => ReppoMode::Unconfigured,
            _ => {
                if reppo_credit_token.is_some() {
                    ReppoMode::LiveLite
                } else if reppo_api_key.is_some() {
                    ReppoMode::LiveApi
                } else {
                    ReppoMode::Unconfigured
                }
            }
        };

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
            reppo: ReppoConfig {
                mode: reppo_mode,
                api_key: reppo_api_key,
                credit_token: reppo_credit_token,
                base_url: env_or("REPPO_BASE_URL", "https://eval.reppo.xyz")
                    .trim_end_matches('/')
                    .to_string(),
                live_min_amount_cents: env_or("REPPO_LIVE_MIN_AMOUNT_CENTS", "5000")
                    .parse()
                    .unwrap_or(5000),
                daily_budget_usd: env_or("REPPO_DAILY_BUDGET_USD", "2.0")
                    .parse()
                    .unwrap_or(2.0),
            },
            kite: KiteConfig {
                mode: kite_mode,
                chain: env_or("KITE_CHAIN", "base"),
                payee: env_opt("KITE_PAYEE"),
                payout_command: env_opt("KITE_PAYOUT_COMMAND"),
                status_command: env_opt("KITE_STATUS_COMMAND"),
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
            "reppo": self.reppo.label(),
            "reppo_live_min_usd": self.reppo.live_min_amount_cents as f64 / 100.0,
            "reppo_daily_budget_usd": self.reppo.daily_budget_usd,
            "payment_rail": self.kite.label(),
            "assurance_policy": {
                "medium_may_release": self.allow_medium_assurance,
                "fixture_may_release": self.allow_fixture_release
            }
        })
    }
}
