# X post — SERV Hackathon 02 Expansion Round

**Goal:** explain Graph Sharding on Tranche, tag `@openservai`, attach a screenshot or video of the graph, then paste the X URL into `https://openserv.typeform.com/to/jPamvEJA`.

## Ready to post — main post

> Graph Sharding on Tranche for @openservai SERV Hackathon 02 Expansion Round.
>
> I split my proof-gated payment acceptance into a real SERV v3 graph. Code
> checks run first, Jev makes decisions, small/large models are used per step,
> and my Rust policy gate still has final authority. Kite Passport settlement is
> unchanged. Two graphs are combined.
>
> `tranche-verification` `gr_344e990d944c1bc5`
> `tranche-release-policy` `gr_3425e03aca03a9e4`
>
> Script steps are sandboxed; external GitHub/demo/Kite checks stay in code. No
> graph can move money. [screenshot attached]
>
> Live: https://tranche-serv.fly.dev
> Code: https://github.com/PhiBao/tranche
> Proof: https://github.com/PhiBao/tranche/blob/main/docs/submission/graph-sharding.md

## Short version (fits tighter)

> Graph Sharding on Tranche for @openservai SERV Hackathon 02 Expansion Round.
>
> Code checks + Jev decisions + per-step models split verification into a real
> SERV v3 graph. A second graph applies policy. Rust policy + Kite Passport
> still move money; no graph can. [screenshot attached]
>
> https://tranche-serv.fly.dev
> https://github.com/PhiBao/tranche

## Thread version

1. Graph Sharding on Tranche for @openservai SERV Hackathon 02 Expansion Round. Code-first, model-second.
2. `tranche-verification` `gr_344e990d944c1bc5`: scripts screen inputs/ground numbers; Jev picks risk; agents judge claim support; output `verification_packet`.
3. `tranche-release-policy` `gr_3425e03aca03a9e4`: evidence + ceiling -> release / bounce / hold. Can't move money; Rust policy + Kite Passport remain final.
4. Script nodes are sandboxed; external GitHub/demo/Kite checks stay in code. Two graphs combined. [screenshots attached]
5. Live: https://tranche-serv.fly.dev · Code: https://github.com/PhiBao/tranche · Proof: https://github.com/PhiBao/tranche/blob/main/docs/submission/graph-sharding.md

## Attachments (pick one or both)

- `docs/submission/graphs/tranche-verification.png`
- `docs/submission/graphs/tranche-release-policy-run.png`
- Public raw links:
  - https://github.com/PhiBao/tranche/raw/main/docs/submission/graphs/tranche-verification.png
  - https://github.com/PhiBao/tranche/raw/main/docs/submission/graphs/tranche-release-policy-run.png
- Or a short screen recording of the console run. The form asks for screenshot or video of the graph.

## Console links (for your reference; you're logged in)

- `tranche-verification`: https://console.openserv.ai/graphs?graph=6b0efe1ee160a7cb115e3db9
- `tranche-release-policy`: https://console.openserv.ai/graphs?graph=6b0f00bde160a7cb115e3dc6

## Posting checklist

- [ ] Tag `@openservai`.
- [ ] Attach screenshot or video of the graph.
- [ ] Mention Graph Sharding explicitly.
- [ ] Include live demo + repo.
- [ ] Post first, then copy the X URL into Typeform field `Share the URL of your X post about your project.`
- [ ] Form: https://openserv.typeform.com/to/jPamvEJA
