# X post — December 17 (weekly update: chained graphs + judge migration)

Combined weekly update: this week's build (chained SERV Graph Sharding) + the
Reppo -> FortyTwo judge migration.

## Ready to post

> Tranche weekly update:
>
> Migrated the independent judge to token-based FortyTwo (DeepSeek) to cut eval cost ~90% (~$0.002 vs ~$0.22 per eval), paid by card credits instead of a Base wallet. Reppo credits ran dry, so this was the clean swap.
>
> This week's build: chained both SERV Graph Sharding graphs end-to-end (verification packet -> policy graph) and put the `gr_` ids + policy agreement on receipts. Checks in code, Jev decides, models judge. Rust policy gate stays final and Kite Passport still settles.
>
> Verified live: reference accepted 100/100, padded claim rejected 10/100.
>
> Live: https://tranche-serv.fly.dev
> Code: https://github.com/PhiBao/tranche
>
> @openservai @GoKiteAI #SERVHackathon

## Short version

> Tranche weekly update: migrated the independent judge to token-based FortyTwo (DeepSeek) to save ~90% per eval, and chained both SERV Graph Sharding graphs end-to-end (verification -> policy) with `gr_` ids on receipts.
>
> Rust policy stays final, Kite Passport settles, reference accepted 100/100, padded claim rejected 10/100.
>
> https://tranche-serv.fly.dev
> @openservai @GoKiteAI #SERVHackathon

## Attachments

- `docs/submission/graphs/tranche-verification.png` (SERV Graph Sharding visual).
- Optional: screenshot of `https://tranche-serv.fly.dev/milestone/?id=ms_ceiling` (live receipt showing "Independent judge · live · deepseek/deepseek-v4.1-flash-1017", accepted 88, held for ceiling).

## Notes

- Single-model judge is a second opinion, not Reppo's multi-evaluator panel; high assurance = SERV live + judge settled.
- Do not tag Reppo.
- Save the post URL for the month-end Builder Rewards claim (this is the second December post; counts as the Dec 14-28 cadence slot).
