# SERV Hackathon 02 Expansion Round — form answers

Form: `https://openserv.typeform.com/to/jPamvEJA`

Required fields from the form are marked **[R]**. Items to confirm are marked **[confirm]**. Human-gated items are not submitted.

## What's your full name? **[R]**
[Your full name]  (console user: `memeshe`)

## What's your email address? **[R]**
kiter2509@gmail.com  (OpenServ console email; confirm which email you used for H02)

## Which track are you submitting to? **[R]**
Kite

## What was your project called in Hackathon 02? **[R]**
Tranche

## What email address or X handle did you use for your Hackathon 02 submission? **[R][confirm]**
`@0xMemeshe` (X; your Tranche post is featured) or `kiter0211@gmail.com` (Kite Passport) or `kiter2509@gmail.com` (OpenServ). Use exactly what you entered on the original H02 form.

## What is your project called? **[R]**
Tranche

## How did you use graph sharding? Which steps did you split into code, decisions and agents? **[R]**

Tranche is already a proof-gated acceptance graph. For the expansion round I added a real SERV v3 Graph Sharding split in the OpenServ console.

Two graphs were generated and run:

- `tranche-verification` (`gr_344e990d944c1bc5`): splits verification into script steps (structural presence, injection screening, numeric grounding), Jev decision steps (risk tier, claim support), and agent steps (claim-support analysis, packet writing). It cannot run network/file checks inside sandboxed scripts, so Tranche's Rust layer still fetches GitHub/README/demo and computes deterministic checks and feeds a JSON evidence bundle in.
- `tranche-release-policy` (`gr_3425e03aca03a9e4`): splits policy into evidence extraction, ceiling/verdict checks, decision, and structured output. It outputs release/bounce/hold but cannot move money.

The verification output `verificationPacket` is fed into the policy graph. The Rust policy gate remains the final authority; Kite Passport settlement is unchanged. Graph Sharding runs the main judgment and policy operations in sharded form; external payments and public-URL checks stay in code. Console screenshots and exact run outputs are in `docs/submission/graph-sharding.md`. Two graphs are combined (bonus).

## What's the URL of your GitHub repository? **[R]**
https://github.com/PhiBao/tranche

## What's your OpenServ organization ID? **[R]**
6ab6624ed0909eb18cc7efc9

## Share the URL for your project, such as a demo, website, or GitHub repository. **[R]**
https://tranche-serv.fly.dev

## Share the URL of your X post about your project. **[R][human-gated]**
[Post first. Explain Graph Sharding, tag @openservai, add a screenshot or video of the graph. Then paste the X URL. Draft below.]

## Share one additional project URL, if you have one. **[optional]**
https://tranche-serv.fly.dev/receipt/?slug=c6ac72kq2rc4

## Upload a screenshot of your graph from the console. **[optional]**
- `docs/submission/graphs/tranche-verification.png`
- `docs/submission/graphs/tranche-release-policy-run.png`

## Is data collection enabled for your project? **[R]**
Yes

## What has your experience with SERV Graph Sharding been like? **[optional]**
Generation splits a real prompt into typed steps quickly. Script steps are sandboxed and cannot call network/files, so external GitHub/demo/Kite checks must stay in app code. The generated graphs were conservative; Graph A returned `unsupported` even though deterministic checks passed, and Graph B correctly did not release. Run history and per-step timings are useful. No streaming. The graph must be called with `/v1/responses`, `model=gr_…`, `instructions`, no user message. Not yet live-tested from Tranche backend because `SERV_API_KEY` was removed.

## May we share your feedback as a quote on our website or social media? **[optional]**
Yes, OpenServ may share my feedback as a quote.

## Would you like to receive OpenServ updates and event announcements? **[optional]**
Yes, I agree to receive updates.

## X post draft (for field: X post URL)

> Graph Sharding on Tranche for @openservai SERV Hackathon 02 Expansion Round.
>
> Two SERV v3 graphs split my proof-gated payment acceptance into code, Jev
> decisions, and model steps:
>
> `tranche-verification` `gr_344e990d944c1bc5`: scripts screen inputs/ground
> numbers; decisions pick risk; agents judge claim support.
>
> `tranche-release-policy` `gr_3425e03aca03a9e4`: evidence + ceiling -> release /
> bounce / hold. Can't move money; the Rust policy gate + Kite Passport still do.
>
> Code-first, model-second. External GitHub/demo checks stay in code; sandboxed
> scripts have no network. [screenshot/video attached]
>
> Tranche: https://tranche-serv.fly.dev
> Receipt: https://tranche-serv.fly.dev/receipt/?slug=c6ac72kq2rc4
> #SERVHackathon

## Human-gated

- Confirm expansion deadline (not published on page/form).
- Confirm name/email/prior H02 identifier.
- Post X + paste X URL.
- Submit form.
