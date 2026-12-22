# Kite x SERV Builder Rewards — December plan (Tranche)

Program: <https://gokite.community/online/kite-serv-builder-rewards-2026-12>
Window: December 2026 - February 2027. Same requirements for H02 returners and new builders.

## Money

- 5 USDC/month/team: 1+ meaningful merge into `main` + X every 2 weeks
- 15 USDC streak bonus, once, if all 3 months qualify
- 100 USDC Best Improvement/month + 50 USDC runner-up (Kite + OpenServ pick)

## December qualification state (as of Dec 12)

- [x] Repo public + MIT licence, branch `main`.
- [x] EC registration merged: <https://github.com/electric-capital/open-dev-data/pull/3184> (Dec 7). Work counts after merge.
- [x] SERV Graph + Kite together: graphs `gr_344e990d944c1bc5`, `gr_3425e03aca03a9e4`; Kite Passport settlement receipt `c6ac72kq2rc4` (tx `0xe5f507…ea301`).
- [x] **Code merge:** `0f08459` "Wire SERV Graph Sharding (v3) into Tranche with v2 fallback" on `main`, author `PhiBao <kiter0211@gmail.com>`. Backend calls `/v1/responses` with `gr_…` as model, input in `instructions`, no streaming; falls back to v2 chat on error; policy graph is advisory, Rust `decide()` stays final. 31 Rust tests pass.
- [x] Redeploy Fly Dec 12: app recreated (`tranche-serv` was deleted; fresh volume + machine), then redeployed again after setting `SERV_API_KEY` secret from local `backend/.env`. Health: `serv=live`, `serv_graph_mode=v3`. Seeded sample `sub_3307fb80107b463aaa1aee96b0bee4d7`: `engine=serv_graph_live`, decision `accept`, policy advisory `hold`; held at `review/medium` because independent judge is sandbox (no token). Ticker header removed (`5e41c74`) and verified absent on live HTML.
- [ ] X post #1 by ~Dec 14.
- [ ] X post #2 by ~Dec 28.
- [ ] Monthly claim form at month end (link shared by OpenServ; payout by Jan 10).

## Week 1 ship (done Dec 12, except redeploy)

- `SERV_GRAPH_VERIFICATION_ID`, `SERV_GRAPH_POLICY_ID`, `SERV_GRAPH_MODE` in config + `backend/.env.example`; graph ids in `fly.toml` env (public ids, not secrets).
- `serv::judge_via_graph`, `serv::policy_gate`, pure bundle/request builders + 7 new unit tests.
- Assurance treats `serv_graph_live` as live in `executor.rs` + `api.rs` refresh.
- Policy advisory recorded on the review node `output_json.graph_policy`; never overrides `decide()`.
- `engine_report` now exposes `serv_graph_verification`, `serv_graph_policy`, `serv_graph_mode`; EngineStrip shows "live · graph" in v3.
- Dockerfile uses `pnpm exec next build` (pnpm wrapper exits 1 on the Next security-audit nudge even though artifacts build; direct invocation exits 0).

## Week 2 shipped (Dec 17)

Chained the two graphs end-to-end: Graph A's raw `verification_packet` (score-normalized) is fed verbatim into Graph B together with the independent judge verdict; the Rust decision is NOT passed in, so the advisory stays independent. The review node now records `graph_policy.agreement` (`agree`/`disagree`, hold==review) plus `rust_final_decision`, and its cost includes both graphs. Conservative-reject guard: if Graph A rejects while every deterministic check passed, v2 judges second (recorded as `serv_live`). Receipt + milestone pages show both `gr_` ids, the policy decision/agreement, and count `live_api` independent judge as live (previously showed advisory). Local proof: ms_reference -> review pass (score 88 via graph, policy `hold` agreeing with Rust `review`); independent judge returned 402 insufficient credits (no charge) so it correctly held at medium. 39 Rust tests pass.

## Week 3 shipped (Dec 22)

Portable proof receipts + verification-cost transparency. Every receipt now embeds a `proof` artifact (`tranche-proof-receipt/v1`, also at `GET /api/receipts/{slug}/proof`): verdicts, evidence/graph hashes, SERV graph run ids + policy agreement, settlement, and a per-node cost roll-up (SERV review vs independent judge; script nodes $0). `proof_hash` is a SHA-256 fingerprint over a fixed-order canonical string included as `hash_input` in the artifact (integrity fingerprint, not a signature). Receipt UI gained a "Portable proof" section with Download proof JSON + Copy proof link, and the judge cost on the verdict column. Local live proof: ms_reference released/high, total verification cost $0.005377 (SERV $0.004349 + judge $0.001028); hash recomputed externally and matched. 42 Rust tests pass (2 new proof tests). Also swapped the stale `reppo` criteria keyword for `fortytwo` in graph compilation.

## Week 4 shipped (Dec 22): Funded verification

Deepened the Kite integration beyond payout:

- **Kite Passport spending sessions** attached per milestone with a hard USD-micro budget, expiry, and operator-token protection (`POST /api/milestones/{id}/verification-session`).
- **Paid x402 evidence nodes** (`rendered` via web.cyberwarex.com/fetch $0.002, `screenshot` via web.cyberwarex.com/screenshot $0.005) added to funded graphs (v3) before SERV review; adapter `scripts/kite_evidence.sh` uses `kpass session execute` with a stable per-checkpoint idempotency key and writes every attempt to a `verification_expenses` ledger.
- **Delivery checkpoints** (`demo` ≈20s/45s, `watch` 6h/24h): accepted verdicts hold the payment until scheduled checkpoints pass; a worker/endpoint (`POST /api/milestones/{id}/checkpoints/run-due`) re-runs the free demo check plus paid evidence inside the remaining budget, then settles the held payment. Approval/Kite retry refuse early settlement while checkpoints are pending.
- **Proof receipt v2** includes mode, budget, spend ledger, checkpoints; `costs_usd.total` includes settled Kite x402 spend.
- **Safeguards**: per-milestone builder address, stable payout idempotency key, strict settled parsing, budget/expiry/unconfigured skips with zero spend, checkpoint claim atomicity + restart recovery.
- **Verified locally with a stubbed `kpass`** (no real spend): demo-mode funded run settled $0.021 across initial + 2 checkpoints, proof v2 hash recomputed, screenshot served; budget-cap test settled $0.002 and skipped the $0.005 screenshot with no overspend. 47 Rust tests pass.
- Fly deploy has `KITE_VERIFICATION_COMMAND=/app/scripts/kite_evidence.sh` and `EVIDENCE_DIR=/data/evidence`; paid evidence stays `unconfigured`/skipped (zero spend) until an operator attaches a real passkey-approved session.
- **Live Fly proof (Dec 22):** `ms_funded` seeded in demo mode. Initial verdict accepted, payment **held** with checkpoints 1 passed / 2-3 scheduled; `run-due` after ~20s and ~45s passed both checkpoints; payment settled on the labeled ledger rail; receipt `b7j3vsjhqepr` proof v2 hash recomputed OK, `costs_usd.kite_x402 = 0.0` because paid evidence correctly skipped unconfigured (no session attached). **Live x402 proof (Dec 22, real Passport session):** operator approved a dedicated Kite Passport session (`agent_session_01a29c54-4039-725e-b1b9-b6824b657eb3`, cap $0.01/tx, $0.05 total, 1h). Milestone `ms_58d3da8f63f545a6a5b48fad534cf5c9` ran demo mode with a $0.03 budget: 6 real x402 payments (3 × rendered at actual $0.001 + 3 × screenshot at $0.005 = **$0.018 settled**, each with a Base tx hash), 3/3 checkpoints passed, payment released, receipt `w6tr2dhrhw4s` proof v2 hash valid with `costs_usd.kite_x402 = 0.018`. Adapter now records the actual settled amount and tx hash from the `kpass` response instead of catalog prices.
- Remaining for full `watch` (6h/24h) reliability: Fly suspends idle machines, so due checkpoints need an external cron hitting `POST /api/milestones/{id}/checkpoints/run-due` or an always-on worker. `instant`/`demo` work today.

## Still to do in December

1. **(Done Dec 12)** SERV key set + live-verified. independent judge standard API path wired Dec 12 (`live_api`, `/api/v1/agents/evals`, Bearer `rk_` key): local seeded run settled independent judge accept 99/100 (`cmxkhni9j000108l4sr5ynus7`), final `release/high`, receipt `4h8n6kc4qn79` (local DB). Same 440-credit cost; threshold gate + daily cap apply.
2. **X #1 by Dec 14** (draft below). **X #2 by Dec 28** (before/after + chained graphs).
3. Week 2 (optional but planned): chain policy graph as recorded advisory live, fix Graph A conservatism (it returned `unsupported` despite passing checks), show `gr_` ids on receipt UI.
4. Claim freeze Dec 29-31: collect commit links, X URLs, EC proof, wallet address; submit monthly form.

## X post #1 — ready to copy (post ~Dec 13-14)

Attach: `docs/submission/graphs/tranche-verification.png` (and optionally the release-policy run shot).
Public image: https://github.com/PhiBao/tranche/raw/main/docs/submission/graphs/tranche-verification.png

> Kite x SERV Builder Rewards — December update for Tranche 🪁
>
> This month I wired SERV Graph Sharding (v3) into Tranche for real: verification + policy graphs (`gr_344e…`, `gr_3425…`), called via `/v1/responses` with input in `instructions`. v2 stays as fallback, my Rust policy gate stays final, and Kite Passport still settles. No graph can move money. [graph screenshot]
>
> Live: https://tranche-serv.fly.dev · Code: https://github.com/PhiBao/tranche
>
> @openservai @GoKiteAI #SERVHackathon

## X post #2 — draft ready (post by Dec 28)

See `docs/submission/x-post-2026-12-28-week3.md` (funded verification flagship + December build recap).

## Claim form fields (submit end of month)

- Repo: https://github.com/PhiBao/tranche
- EC evidence: https://github.com/electric-capital/open-dev-data/pull/3184 (merged Dec 7)
- Commits: `0f08459` +"Wire SERV Graph Sharding (v3) into Tranche with v2 fallback" (+ any follow-ups)
- X posts: [paste both URLs]
- One-line summary: Wire SERV v3 Graph Sharding verification + advisory policy graphs into Tranche with v2 fallback; redeploy + live run proof.
- Wallet: [confirm USDC payout address — human-gated]

## Human-gated

- Set Fly secrets in a terminal (keys were removed locally; never paste in chat): `fly secrets set SERV_API_KEY=<key> --app tranche-serv` and optionally `REPPO_CREDIT_TOKEN=<token>`. Get/create a SERV key at https://console.openserv.ai/settings/api-keys. independent judge token was shown once at purchase; if lost, top up via `scripts/x402-credits/buy.mjs` with the builder wallet key.
- Post both X updates; confirm X handle.
- Confirm payout wallet address.
- Submit monthly claim form; confirm expansion-round deadline separately.
