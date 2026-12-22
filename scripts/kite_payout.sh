#!/usr/bin/env bash
# Kite Agent Passport payout adapter for Tranche.
#
# Tranche calls this script with:
#   TRANCHE_PAYMENT_ID, TRANCHE_AMOUNT_CENTS, TRANCHE_CURRENCY,
#   TRANCHE_RECIPIENT (the builder handle), TRANCHE_MILESTONE, TRANCHE_PAYEE
#
# Requirements:
#   - `kpass` installed and the operator signed in WITH A PASSKEY
#   - TRANCHE_RECIPIENT_ADDRESS (per-milestone builder wallet), falling back
#     to KITE_RECIPIENT_ADDRESS (server default) when unset
#   - KITE_CHAIN (default: base)
#
# This script only *creates* the Passport approval request. It prints the
# approval URL and the request id. The operator approves with their passkey,
# then Tranche calls KITE_STATUS_COMMAND (see kite_status.sh) to settle and
# record the transaction.

set -euo pipefail

if ! command -v kpass >/dev/null 2>&1; then
  echo "kpass is not installed. Install Kite Passport: curl -fsSL https://cli.gokite.ai/install.sh | bash" >&2
  exit 127
fi

RECIPIENT="${TRANCHE_RECIPIENT_ADDRESS:-${KITE_RECIPIENT_ADDRESS:-}}"
if [ -z "$RECIPIENT" ]; then
  echo "TRANCHE_RECIPIENT_ADDRESS or KITE_RECIPIENT_ADDRESS is required for a Passport payout." >&2
  exit 2
fi

cents="${TRANCHE_AMOUNT_CENTS:?TRANCHE_AMOUNT_CENTS is required}"
amount="$(printf '%d.%02d' $((cents / 100)) $((cents % 100)))"

# Stable idempotency key (set by the backend per payment) so a retry of the
# same payment cannot double-pay.
IDEMPOTENCY_ARGS=()
if [ -n "${TRANCHE_IDEMPOTENCY_KEY:-}" ]; then
  IDEMPOTENCY_ARGS+=(--idempotency-key "$TRANCHE_IDEMPOTENCY_KEY")
fi

KPASS_NO_BROWSER=1 kpass wallet send \
  --no-interactive \
  --chain "${KITE_CHAIN:-base}" \
  --to "$RECIPIENT" \
  --amount "$amount" \
  --asset "${TRANCHE_CURRENCY:-USDC}" \
  "${IDEMPOTENCY_ARGS[@]}" \
  --output json
