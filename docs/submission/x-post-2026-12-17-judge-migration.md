# X post — December 17 (judge migration)

Weekly update introducing the Reppo -> FortyTwo independent judge migration.

## Ready to post

> Tranche update: migrated the independent verifier from Reppo to FortyTwo Network.
>
> Reppo credits ran dry, and this is the SERV x Kite track — so I replaced the
> ~$0.22/eval panel with a ~$0.002/eval OpenAI-compatible judge (DeepSeek on
> FortyTwo). Card credits, no Base wallet needed.
>
> What stayed the same: SERV Graph Sharding still splits verification + policy
> into script / Jev decision / agent steps, and Kite Passport still settles.
> Rust policy gate remains final. Only the second opinion changed.
>
> Verified: reference build accepted 100/100, padded claim rejected 10/100.
>
> Live: https://tranche-serv.fly.dev
> Code: https://github.com/PhiBao/tranche
>
> @openservai @GoKiteAI #SERVHackathon

## Short version

> Tranche migrated its independent judge from Reppo (~$0.22/eval, Base wallet)
> to FortyTwo DeepSeek (~$0.002/eval, card credits).
>
> SERV Graph Sharding + Kite Passport unchanged; Rust policy still final.
> Reference accepted, padded claim rejected 10/100.
>
> https://tranche-serv.fly.dev
> @openservai @GoKiteAI #SERVHackathon

## Attachments

- Optional: screenshot of a receipt showing "Independent judge · live · deepseek/deepseek-v4.1-flash-1017".
- Receipt to capture: https://tranche-serv.fly.dev/milestone/?id=ms_ceiling (latest live judge run, accepted 88, held for ceiling).
- Or reuse `docs/submission/graphs/tranche-verification.png` for the SERV Graph Sharding visual.

## Notes

- Be precise: single-model judge is a second opinion, not Reppo's multi-evaluator panel; high assurance now = SERV live + judge settled.
- Do not tag Reppo.
- Save the post URL for the month-end Builder Rewards claim (this is the second December post).
