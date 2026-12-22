#!/usr/bin/env bash
# Kite Passport paid-evidence adapter for Tranche.
#
# Tranche calls this script with:
#   KITE_SESSION_ID        Passport spending session approved by the operator
#   KITE_EVIDENCE_KIND     rendered | screenshot
#   KITE_TARGET_URL        builder demo URL to collect evidence for
#   KITE_IDEMPOTENCY_KEY   stable per-checkpoint key (sent to Passport)
#   KITE_EVIDENCE_DIR      directory artifact files are written to
#
# Catalog allowlist (fixed; the target URL is data, never the endpoint):
#   rendered   GET web.cyberwarex.com/fetch?url=&format=markdown     $0.002
#   screenshot GET web.cyberwarex.com/screenshot?url=&fullpage=false $0.005
#
# Prints one normalized JSON object for the backend:
#   {"status":"settled|failed","cost_micros":N,"payment_ref":..,
#    "file_name":..,"detail":".."}
# Handled merchant failures still exit 0 with status=failed so the backend
# records them in the expense ledger instead of crashing verification.

set -uo pipefail

kind="${KITE_EVIDENCE_KIND:?KITE_EVIDENCE_KIND is required}"
target="${KITE_TARGET_URL:?KITE_TARGET_URL is required}"
session_id="${KITE_SESSION_ID:?KITE_SESSION_ID is required}"
idem="${KITE_IDEMPOTENCY_KEY:?KITE_IDEMPOTENCY_KEY is required}"
out_dir="${KITE_EVIDENCE_DIR:-data/evidence}"

emit_failed() {
  jq -n --arg d "$1" '{status:"failed", cost_micros:0, detail:$d}'
  exit 0
}

command -v kpass >/dev/null 2>&1 || emit_failed "kpass is not installed"

# Optional: materialize Passport auth files from a Fly secret bundle
# (base64 of a tar containing config.json, agent.json, sessions.json).
if [ -n "${KITE_PASSPORT_BUNDLE_B64:-}" ]; then
  mkdir -p "$HOME/.kite-passport" && chmod 700 "$HOME/.kite-passport" || emit_failed "cannot prepare kpass config dir"
  if ! printf '%s' "$KITE_PASSPORT_BUNDLE_B64" | base64 -d 2>/dev/null | tar -xz -C "$HOME/.kite-passport" 2>/dev/null; then
    emit_failed "could not unpack Passport auth bundle"
  fi
  chmod 600 "$HOME/.kite-passport/"*.json 2>/dev/null || true
fi

mkdir -p "$out_dir" || emit_failed "cannot create evidence directory"

encoded="$(printf '%s' "$target" | jq -Rr '@uri')"

case "$kind" in
  rendered)
    merchant_url="https://web.cyberwarex.com/fetch?url=${encoded}&format=markdown"
    price_micros=2000
    ext="md"
    ;;
  screenshot)
    merchant_url="https://web.cyberwarex.com/screenshot?url=${encoded}&fullpage=false&width=1280"
    price_micros=5000
    ext="png"
    ;;
  *)
    emit_failed "unknown evidence kind: $kind"
    ;;
esac

raw_file="$(mktemp)"
trap 'rm -f "$raw_file"' EXIT

if ! KPASS_NO_BROWSER=1 kpass session execute \
      --no-interactive \
      --session-id "$session_id" \
      --url "$merchant_url" \
      --method GET \
      --idempotency-key "$idem" \
      --output json >"$raw_file" 2>/tmp/kite-evidence.err; then
  detail="$(jq -r '.user_message // .hint // .error // .message // empty' "$raw_file" 2>/dev/null)"
  [ -n "$detail" ] || detail="$(head -c 300 /tmp/kite-evidence.err 2>/dev/null)"
  emit_failed "kpass session execute failed: ${detail:-no detail}"
fi

# The execute envelope carries the merchant body base64-encoded
# (x402.response_body_base64); fall back to a parsed body when present.
body_b64="$(jq -r '.x402.response_body_base64 // .response_body_base64 // empty' "$raw_file")"
body_file="$(mktemp)"
if [ -n "$body_b64" ]; then
  printf '%s' "$body_b64" | base64 -d >"$body_file" 2>/dev/null \
    || emit_failed "could not decode merchant response body"
else
  jq -c '.x402.parsed_response_body // .parsed_response_body // .response_body // empty' "$raw_file" >"$body_file" 2>/dev/null
  [ -s "$body_file" ] || emit_failed "execute response carried no merchant body"
fi

file_name="${idem}.${ext}"
out_path="${out_dir}/${file_name}"

if [ "$kind" = "rendered" ]; then
  if jq -e '.content' "$body_file" >/dev/null 2>&1; then
    jq -r '.content' "$body_file" >"$out_path"
  else
    cp "$body_file" "$out_path"
  fi
else
  if jq -e '.png_base64' "$body_file" >/dev/null 2>&1; then
    jq -r '.png_base64' "$body_file" | base64 -d >"$out_path" 2>/dev/null \
      || emit_failed "could not decode screenshot png_base64"
  else
    cp "$body_file" "$out_path"
  fi
fi
rm -f "$body_file"

# Record what Passport actually settled, not the catalog list price:
# payment.amount is the charged amount in micro-units; fall back to
# amount_onchain or payment_requirement.amount when absent.
actual_micros="$(jq -r '
  (.payment.amount // .x402.payment_response.amount // empty) as $a
  | if ($a | tostring | test("^[0-9]+$")) then $a
    elif (.payment_requirement.amount_onchain // empty | tostring | test("^[0-9]+$")) then .payment_requirement.amount_onchain
    elif (.payment_requirement.amount // empty) then ((.payment_requirement.amount | tonumber) * 1000000 | round)
    else empty end
' "$raw_file" 2>/dev/null)"
if [ -z "$actual_micros" ] || [ "$actual_micros" -lt 0 ] 2>/dev/null; then
  actual_micros="$price_micros"
fi

payment_ref="$(jq -r '.payment.transaction_hash // .x402.payment_response.transaction // .payment_id // .x402.payment_id // .id // empty' "$raw_file")"

jq -n \
  --argjson cost "$actual_micros" \
  --arg ref "$payment_ref" \
  --arg file "$file_name" \
  --arg kind "$kind" \
  --argjson listed "$price_micros" \
  '{
     status: "settled",
     cost_micros: $cost,
     listed_price_micros: $listed,
     payment_ref: (if $ref == "" then null else $ref end),
     file_name: $file,
     detail: ("paid evidence collected (" + $kind + ")")
   }'
