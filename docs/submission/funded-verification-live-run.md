# Funded verification — live run checklist (operator, human-gated)

Real x402 spend only happens after a passkey-approved Kite Passport session
is attached to a milestone. Everything below is done by the operator in a
terminal with `kpass`; never paste keys or session secrets into chat.

1. **Create a dedicated spending session** (small cap, short TTL):

   ```bash
   kpass session create \
     --separate \
     --task-summary "Tranche funded verification: one demo milestone" \
     --max-amount-per-tx 0.01 \
     --max-total-amount 0.05 \
     --ttl 1h \
     --output json
   ```

   Open the approval URL, approve with the passkey, then poll
   `kpass session status --request-id <id>` until active. Note the session id.

2. **Attach it to a milestone** on Fly (requires `OPERATOR_TOKEN` header if set):

   ```bash
   curl -X POST https://tranche-serv.fly.dev/api/milestones/ms_funded/verification-session \
     -H 'Content-Type: application/json' \
     -H "X-Operator-Token: $OPERATOR_TOKEN" \
     -d '{"session_id":"<session id>","budget_micros":50000,"expires_at":"<RFC3339>"}'
   ```

3. **Run the seeded sample** (`ms_funded`, demo window ≈20s/45s):

   ```bash
   curl -X POST https://tranche-serv.fly.dev/api/milestones/ms_funded/sample
   ```

   Initial verification buys rendered content ($0.002) + screenshot ($0.005)
   through the adapter. The accepted verdict holds the payment and schedules
   checkpoints 2 and 3.

4. **Run due checkpoints** after each due time:

   ```bash
   curl -X POST https://tranche-serv.fly.dev/api/milestones/ms_funded/checkpoints/run-due
   ```

   Each checkpoint re-collects paid evidence inside the remaining budget. When
   checkpoint 3 passes, the held payment settles on the configured rail and the
   proof receipt v2 records the spend ledger and checkpoint timeline.

5. **Check** `GET /api/milestones/ms_funded` → `verification.expenses` shows
   `settled` rows with payment refs; the receipt's `proof` shows
   `costs_usd.kite_x402` and `verification.checkpoints` all `passed`.

Note: Fly currently runs `KITE_MODE=ledger` for the public demo, so the payout
rail settles on the labeled demo ledger. Switch `KITE_MODE=passport` (with the
operator passkey flow) for a real Base payout.

## What was run on Dec 22 (verified)

- Operator signed in via `kpass login` in the browser, registered agent
  `opencode`, and approved a separate session: $0.01/tx, $0.05 total, 1h.
- The Fly container has no interactive login, so the adapter unpacks
  `KITE_PASSPORT_BUNDLE_B64` (base64 tar of `~/.kite-passport/{config,agent,sessions}.json`)
  into `$HOME/.kite-passport` with 0600 perms when set. Remove the Fly secret
  when no longer needed; it contains a long-lived login JWT.
- Actual charges observed: rendered `web.cyberwarex.com/fetch` = $0.001 (catalog
  listed $0.002), screenshot = $0.005. The adapter records `payment.amount`
  (micros) and `payment.transaction_hash` from the `kpass` response; the budget
  gate still reserves the higher catalog price.
- Demo run receipt: `w6tr2dhrhw4s` — 3 checkpoints, 6 x402 payments, $0.018
  settled, proof v2 valid.
