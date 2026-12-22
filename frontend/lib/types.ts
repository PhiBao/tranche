export type MilestoneState =
  | "draft"
  | "open"
  | "submitted"
  | "verifying"
  | "needs_review"
  | "released"
  | "bounced";

export type NodeKind = "script" | "agent" | "external";

export interface GraphNode {
  id: string;
  kind: NodeKind;
  label: string;
  check?: string | null;
  tokens?: string[];
  hint?: string | null;
}

export interface AcceptanceGraph {
  version: number;
  criteria: string;
  nodes: GraphNode[];
}

export interface MilestoneSummary {
  id: string;
  title: string;
  builder: string;
  amount_cents: number;
  ceiling_cents: number;
  currency: string;
  state: MilestoneState;
  verification_mode: string;
  verification_budget_micros: number;
  created_at: string;
  updated_at: string;
  program_name: string;
  submission_count: number;
  last_decision: string | null;
  last_payment_status: string | null;
  last_receipt_slug: string | null;
}

export interface EngineReport {
  serv: "live" | "unconfigured";
  serv_model: string;
  serv_graph_verification?: string | null;
  serv_graph_policy?: string | null;
  serv_graph_mode?: string;
  judge?: string;
  judge_model?: string;
  judge_provider?: string | null;
  kite_verification?: string;
  kite_verification_session_env?: boolean;
  payment_rail: "kite_passport" | "ledger";
  assurance_policy: {
    medium_may_release: boolean;
    fixture_may_release: boolean;
  };
}

export interface NodeRun {
  id: string;
  submission_id: string;
  node_id: string;
  seq: number;
  kind: NodeKind;
  label: string;
  status: "pending" | "running" | "pass" | "fail" | "warn" | "skipped" | "blocked";
  detail: string;
  evidence_url: string | null;
  cost_usd: number;
  latency_ms: number;
  output_json: string | null;
  created_at: string;
}

export interface Evidence {
  repo_url: string;
  demo_url: string;
  readme_url: string;
  claim: string;
  label?: string;
}

export interface VerdictView {
  id: string;
  serv: {
    decision: string;
    score: number;
    summary: string;
    reasons: string[];
    engine: string;
  };
  independent: {
    eval_id: string | null;
    status: string;
    score: number | null;
    decision: string | null;
    confidence: string | null;
    critique: string | null;
    mode: string;
    cost_usd?: number;
  };
  final_decision: "release" | "review" | "bounce";
  assurance: "high" | "medium" | "low";
  created_at: string;
}

export interface PaymentView {
  id: string;
  submission_id: string;
  amount_cents: number;
  currency: string;
  rail: string;
  status: string;
  tx_ref: string | null;
  explorer_url: string | null;
  session_ref: string | null;
  approval_url: string | null;
  note: string;
  created_at: string;
}

export interface EventView {
  id: string;
  milestone_id: string;
  kind: string;
  message: string;
  created_at: string;
}

export interface MilestoneDetail {
  milestone: {
    id: string;
    program_id: string;
    program_name: string;
    title: string;
    builder: string;
    criteria: string;
    amount_cents: number;
    ceiling_cents: number;
    currency: string;
    state: MilestoneState;
    builder_address: string | null;
    verification_mode: string;
    verification_budget_micros: number;
    verification_session_id: string | null;
    verification_expires_at: string | null;
    created_at: string;
    updated_at: string;
  };
  verification?: VerificationSummary;
  graph: AcceptanceGraph;
  sample: Evidence | null;
  submission: {
    id: string;
    builder: string;
    evidence: Evidence;
    evidence_hash: string;
    created_at: string;
  } | null;
  history: Array<{
    submission_id: string;
    created_at: string;
    serv_decision: string;
    serv_score: number;
    final_decision: string;
  }>;
  node_runs: NodeRun[];
  verdict: VerdictView | null;
  payment: PaymentView | null;
  receipt_slug: string | null;
  events: EventView[];
  engines: EngineReport;
  public_base_url: string;
  policy: {
    auto_release_ceiling_cents: number;
    tranche_cents: number;
    currency: string;
  };
}

export interface VerificationExpense {
  id: string;
  milestone_id: string;
  submission_id: string | null;
  checkpoint_id: string | null;
  kind: string;
  service_id: string;
  endpoint: string;
  idempotency_key: string;
  requested_micros: number;
  settled_micros: number;
  status: string;
  payment_ref: string | null;
  artifact_id: string | null;
  detail: string;
  created_at: string;
}

export interface VerificationCheckpoint {
  id: string;
  milestone_id: string;
  submission_id: string;
  seq: number;
  due_at: string;
  status: string;
  detail: string;
  created_at: string;
  completed_at: string | null;
}

export interface VerificationSummary {
  mode: string;
  budget_micros: number;
  spent_micros: number;
  remaining_micros: number;
  session_id: string | null;
  expires_at: string | null;
  kite_verification?: string;
  expenses: VerificationExpense[];
  checkpoints: VerificationCheckpoint[];
}

export interface MilestoneListResponse {
  milestones: MilestoneSummary[];
  engines: EngineReport;
}

export interface ProofReceipt {
  schema: string;
  receipt_slug: string;
  issued_at: string;
  milestone: {
    id: string;
    title: string;
    builder: string;
    program_name: string;
    amount_cents: number;
    currency: string;
  };
  evidence_hash: string;
  graph_hash: string;
  verdict: VerdictView | null;
  serv_graphs: {
    verification: string | null;
    policy: string | null;
    policy_decision: string | null;
    policy_agreement: string | null;
  };
  settlement: {
    rail: string;
    status: string;
    tx_ref: string | null;
    explorer_url: string | null;
    amount_cents: number;
    currency: string;
  } | null;
  verification?: {
    mode: string;
    budget_micros: number;
    spent_micros: number;
    remaining_micros: number;
    session_id: string | null;
    expires_at: string | null;
    builder_address: string | null;
    expenses: VerificationExpense[];
    checkpoints: VerificationCheckpoint[];
  };
  costs_usd: {
    total: number;
    serv_review: number;
    independent_judge: number;
    kite_x402?: number;
    currency: string;
  };
  hash_input: string;
  proof_hash: string;
}

export interface ReceiptResponse {
  receipt: { id: string; submission_id: string; slug: string; created_at: string };
  graph_hash: string;
  milestone: {
    id: string;
    title: string;
    builder: string;
    criteria: string;
    amount_cents: number;
    currency: string;
    program_name: string;
  };
  submission: {
    id: string;
    evidence: Evidence;
    evidence_hash: string;
    created_at: string;
  };
  graph: AcceptanceGraph;
  node_runs: NodeRun[];
  verdict: VerdictView | null;
  payment: PaymentView | null;
  engines: EngineReport;
  public_base_url: string;
  proof?: ProofReceipt;
}

export interface HealthResponse {
  ok: boolean;
  service: string;
  version: string;
  time: string;
  engines: EngineReport;
}
