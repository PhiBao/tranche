# SERV Hackathon 02 Expansion Round — Graph Sharding

Goal set: **join the SERV Hackathon 02 Expansion Round by adding real Graph Sharding to Tranche, produce console proof, and prepare submission artifacts. Stop only at human-gated steps.**

## What was built

Two graphs were generated and run in the OpenServ console (`https://console.openserv.ai/graphs`) in `memeshe's Workspace`, org `6ab6624ed0909eb18cc7efc9`. No local env files are required. The user removed all `.env`; local Rust tests still pass with no env. 

### 1. `tranche-verification`

- Console id: **`gr_344e990d944c1bc5`**
- Console URL: `https://console.openserv.ai/graphs?graph=6b0efe1ee160a7cb115e3db9`
- Purpose: verify a builder's claim against milestone criteria and already-computed deterministic checks.
- Generated sharded steps (9 total):
  1. Check structural presence of repo URL, demo URL, README evidence.
  2. Treat claim and README as untrusted; find reviewer-directed instructions; preserve checks.
  3. Extract numeric claims from cleaned claim + README numeric evidence.
  4. Mark numeric claims grounded only if corresponding README evidence is present, semantically corresponding, exactly equal; otherwise unsupported.
  5. Analyze evidence against criteria; prepare criterion-level analysis, score or limitation, reasons, gaps, risk findings.
  6. Determine whether evidence establishes satisfaction without manufacturing missing evidence.
  7. Produce structured claim-support result.
  8. Choose high / medium / block risk tier.
  9. Write `verification_packet` with check summaries, verdict, assurance.
- Run input used a real Tranche evidence bundle: `milestoneCriteria`, `claim`, `repoUrl`, `demoUrl`, `readmeUrl`, `readmeExcerpt`, `repoPublic:true`, `readmeMentionsServ:true`, `demoHttpStatus:200`, `deterministicChecks` (repo/readme/demo/grounded/safety pass).
- Run output (verbatim, condensed):
```json
{
  "verification_packet": {
    "checks": [
      "Required repository, demo, and README inputs are present.",
      "Repository public check passed.",
      "README SERV Reasoning check passed.",
      "Demo responded with HTTP 200.",
      "No material numeric claims required grounding.",
      "No reviewer-directed instruction patterns were detected."
    ],
    "verdict": {
      "decision": "unsupported",
      "score": 1,
      "reasons": [
        "Repository public check passed.",
        "README SERV Reasoning check passed.",
        "Demo responded with HTTP 200.",
        "No material numeric claims in the claim required grounding."
      ]
    },
    "assurance": "Medium assurance: the listed checks passed, but they do not establish support for the claim; the verdict remains unsupported."
  }
}
```
Screenshot: `docs/submission/graphs/tranche-verification.png`

### 2. `tranche-release-policy`

- Console id: **`gr_3425e03aca03a9e4`**
- Console URL: `https://console.openserv.ai/graphs?graph=6b0f00bde160a7cb115e3dc6`
- Purpose: policy gate. `release` / `bounce` / `hold`. Cannot move money.
- Generated sharded steps (4 total):
  1. Examine `verificationPacket` as evidence; find failed checks, claim support, injection, contradictions, hard criteria.
  2. Check `amountCents <= ceilingCents`, verdict exactly `accept` or `supported`, missing operands -> null.
  3. Apply release policy; return final decision.
  4. Produce structured `{final_decision, reason, checks_failed, within_ceiling, assurance}`.
- Run input used Graph A's `verification_packet` mapped to `verificationPacket`, `amountCents:10`, `currency:"USDC"`, `ceilingCents:10`.
- Run output (verbatim, condensed):
```json
{
  "final_decision": "bounce",
  "reason": "The packet explicitly labels the claim unsupported and says the checks do not establish support. No contradiction or hard-criterion failure is established. Assurance is medium, and whether additional evidence could fix the gap is unknown.",
  "checks_failed": false,
  "within_ceiling": true,
  "assurance": "not_high"
}
```
Screenshot: `docs/submission/graphs/tranche-release-policy-run.png`

## Two-graph pipeline (combines more than one graph)

```
Tranche evidence bundle
  -> Graph A `gr_344e990d944c1bc5`  (tranche-verification)
  -> verificationPacket
  -> Graph B `gr_3425e03aca03a9e4`  (tranche-release-policy)
  -> final_decision
  -> Tranche Rust policy gate      (final authority; no SERV graph can move money)
  -> Kite Passport settlement       (unchanged; separate from sharding)
```

Currently Graph A and Graph B were run in the console and Graph A's output was mapped into Graph B manually. A thin app-side caller can chain `response.output_text`; not claimed as a single automated production call in Tranche yet.

## What Graph Sharding adds

- Code-first, model-second split: script steps run generated JavaScript sandboxed (no network/files/imports); decision steps run on Jev; agent steps use a small/large SERV model per step.
- Tranche already compiled a 7-node acceptance graph on v2. Graph Sharding adds the real SERV v3 sharded graph, inspectable per step, with run history, cost, and replay.
- Keep external checks in Tranche: GitHub repo-public, README fetch, demo HTTP, numeric grounding, injection safety, independent judge, Kite settlement. The SERV graph cannot run network/file access inside script nodes.
- Keep the Rust policy gate as final authority. `ALLOW_FIXTURE_RELEASE=false`; `ALLOW_MEDIUM_ASSURANCE=false`. No graph can release funds by itself.

## Backend wiring (Week 1, Dec 12)

Tranche now calls the verification graph from Rust when
`SERV_GRAPH_VERIFICATION_ID` is a `gr_...` id, `SERV_API_KEY` is set, and
`SERV_GRAPH_MODE` is not `off` (default `auto`):

- `POST {SERV_BASE_URL}/responses` with `model=<gr_id>` and the evidence
  bundle JSON-stringified into `instructions`. No `stream` key, no user
  messages (per console guide). Timeout 90s.
- Parses `output_text` (then `output[].content[].text`) into a
  `verification_packet` or direct verdict; maps
  `supported->accept`, `unsupported->reject`, else `revise`. Score `1`
  stays `1` (not multiplied to 100).
- Engine is recorded as `serv_graph_live` with `graph_id`; assurance treats
  it as live. Any graph error falls back to the v2 chat path with a
  `tracing::warn!` (fallback is intentional, not silent success).
- `tranche-release-policy` is called best-effort from the executor as an
  advisory only: result is merged into the review node's
  `output_json.graph_policy` for audit. It never overrides Rust `decide()`.
- `engine_report` exposes `serv_graph_verification`, `serv_graph_policy`,
  `serv_graph_mode` (`v3`/`v2`/`off`). 31 Rust tests pass with no env.

Live-proven Dec 12, 2026 (local backend + Fly):

- Local (`127.0.0.1:8091`, temp DB): `/api/health` showed
  `serv=live`, `serv_graph_mode=v3`. Seeded `ms_reference` run:
  review node `SERV GraphSharding: accept`, `engine=serv_graph_live`,
  `graph_id=gr_344e990d944c1bc5`, latency 15790ms, cost $0.0316;
  `graph_policy` advisory `final_decision=hold` (`gr_3425e03aca03a9e4`,
  $0.0059). Final state `needs_review` (medium assurance, no judge key locally, `ALLOW_MEDIUM_ASSURANCE=false`) — correctly held, not released.
- Fly (`tranche-serv.fly.dev`): `SERV_API_KEY` secret set from local
  `backend/.env` (value never printed), redeployed with ticker header
  removed. Health: `serv=live`, `serv_graph_mode=v3`. Seeded sample
  `sub_3307fb80107b463aaa1aee96b0bee4d7`: review `accept`,
  `engine=serv_graph_live` (`gr_344e…`, $0.0338), policy advisory `hold`
  (`gr_3425…`, $0.0063); final `review/medium` (independent judge unconfigured on Fly —
  no judge key set). One independent judge eval was **not** consumed.

## API shape (from console guide; not live-tested here)

```js
import OpenAI from "openai";
const client = new OpenAI({
  baseURL: "https://inference-api.openserv.ai/v1",
  apiKey: process.env.SERV_API_KEY, // put in backend/.env, never in chat
});
const response = await client.responses.create({
  model: "gr_344e990d944c1bc5",
  instructions: JSON.stringify({ /* evidence bundle */ }),
});
console.log(response.output_text);
```
- Call like a model; `gr_…` as model name; same `SERV_API_KEY`.
- `/v1/responses`; input in `instructions`; user messages ignored; **no streaming**; tool calls pause; structured output if schema attached.

## Real vs labeled

Real:
- Two graphs generated in console.
- Two real console runs; outputs above; screenshots saved.
- Tranche's existing Rust 24 tests pass with no env; frontend builds.
- No `.env` needed for console testing; no secrets stored in repo.

Not claimed:
- Backend graph caller is implemented (`0f08459`) and live-proven Dec 12
  locally and on Fly (see above). `SERV_API_KEY` lives in gitignored
  `backend/.env` locally and as a Fly secret (set from that file without
  printing the value).
- No Kite/independent judge/Passport keys used for this test; settlement remains on the deployed app.
- Generated graph A was conservative (`unsupported`) even though checks passed; we did not patch that output to `accept`. Graph B correctly did not release.
- The deployed Tranche app now runs the v3 graph path (`fly.toml`:
  `SERV_GRAPH_MODE=v3` + both `gr_` ids) with v2 fallback on graph error.
- Public `tranche-serv.fly.dev` remains on ledger self-serve + the real Kite receipt; separate from this expansion test.

## Human-gated

- Confirm expansion-round deadline (not published on page/form); check `@openservai`.
- Post X explaining Graph Sharding; paste X URL; do not submit Typeform without user.
- Submit `https://openserv.typeform.com/to/jPamvEJA`.
- Confirm prior H02 submission identifier (X handle/email).
- Provide a throwaway `SERV_API_KEY` in `backend/.env` (gitignored; never in chat) only if testing live `/v1/responses`.
- No Kite passkey / payment needed for graph testing.
