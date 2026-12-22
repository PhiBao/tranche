"use client";

import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { Suspense, useEffect, useState } from "react";
import { Stamp } from "@/components/Stamp";
import { getJSON } from "@/lib/api";
import { dateTime, decisionLabel, money, shortHash } from "@/lib/format";
import type { ReceiptResponse } from "@/lib/types";

function ReceiptInner() {
  const params = useSearchParams();
  const slug = params.get("slug") ?? "";
  const [data, setData] = useState<ReceiptResponse | null>(null);
  const [error, setError] = useState("");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!slug) {
      setError("No receipt specified.");
      return;
    }
    getJSON<ReceiptResponse>(`/api/receipts/${slug}`)
      .then(setData)
      .catch((err: Error) => setError(err.message));
  }, [slug]);

  if (error && slug === "c6ac72kq2rc4") {
    // Archived Nov 2026 Kite proof. The original Fly app/database were
    // retired in Dec 2026, so this slug now serves the verified snapshot
    // from docs/submission/live-proof.txt instead of a fabricated receipt.
    return (
      <div className="receipt-page">
        <div className="wrap">
          <div className="breadcrumb">
            <Link href="/console">Console</Link>
            <span>/</span>
            <span>Receipt</span>
            <span>/</span>
            <span>c6ac72kq2rc4</span>
          </div>
          <div className="receipt-wrap">
            <article className="receipt">
              <header className="receipt-top">
                <div>
                  <div className="receipt-kicker">Tranche / archived proof receipt</div>
                  <h1 className="receipt-title">Payment released.</h1>
                </div>
                <div className="receipt-meta">
                  <div>Receipt c6ac72kq2rc4</div>
                  <div>Nov 9, 2026 · Archived Dec 2026</div>
                  <div>SERV Hackathon 02 — Kite track</div>
                  <Stamp tone="green">Archived</Stamp>
                </div>
              </header>
              <p className="receipt-note" style={{ marginBottom: "20px" }}>
                Archived snapshot. The live database row was retired when the
                Fly app was recreated on Dec 12, 2026; the facts below are
                transcribed from the verified proof file and the BaseScan
                transaction, not regenerated.
              </p>
              <div className="receipt-grid">
                <div>
                  <div className="receipt-label">Amount moved</div>
                  <div className="receipt-amount">
                    0.10<small>USDC</small>
                  </div>
                  <p className="receipt-note" style={{ marginTop: "10px" }}>
                    Settled on Base mainnet via Kite Passport. Block 55390565,
                    status success.
                  </p>
                </div>
                <div>
                  <div className="receipt-label">Milestone</div>
                  <div className="receipt-value">Kite Passport live settlement</div>
                  <div className="receipt-label" style={{ marginTop: "14px" }}>Builder</div>
                  <div className="receipt-value">@live_builder</div>
                  <div className="receipt-label" style={{ marginTop: "14px" }}>Final decision</div>
                  <div className="receipt-value">release · assurance high</div>
                </div>
              </div>
              <div style={{ marginTop: "20px" }}>
                <div className="receipt-label">Verdict</div>
                <div className="receipt-value">
                  SERV accept 98/100 · Reppo accept 100/100, settled, high confidence
                </div>
                <div className="receipt-label" style={{ marginTop: "14px" }}>Settlement</div>
                <div className="receipt-value">
                  kite_passport · settled
                </div>
                <div className="receipt-label" style={{ marginTop: "8px" }}>From</div>
                <div className="receipt-value">
                  0x2f0E613BaF0e6148C29695f8480981e7970a55DD (Kite Passport wallet)
                </div>
                <div className="receipt-label" style={{ marginTop: "8px" }}>To</div>
                <div className="receipt-value">
                  0xDbFe5c4d0256D2459bB216caB905999Ca41bE349 (demo builder wallet)
                </div>
                <div className="receipt-label" style={{ marginTop: "8px" }}>Transaction</div>
                <div className="receipt-value">
                  <a href="https://basescan.org/tx/0xe5f507ebceb3ca54f78ba5815b9e069e0703c022bd96a8426c2e570016bea301" target="_blank" rel="noreferrer">
                    0xe5f507ebceb3ca54f78ba5815b9e069e0703c022bd96a8426c2e570016bea301 ↗
                  </a>
                </div>
                <div className="receipt-label" style={{ marginTop: "8px" }}>Evidence</div>
                <div className="receipt-value">
                  <a href="https://github.com/PhiBao/tranche/blob/main/docs/submission/live-proof.txt" target="_blank" rel="noreferrer">
                    Verified proof file ↗
                  </a>{" "}
                  ·{" "}
                  <a href="https://github.com/PhiBao/tranche/raw/main/docs/screenshots/live-receipt-kite.png" target="_blank" rel="noreferrer">
                    Original receipt screenshot ↗
                  </a>
                </div>
              </div>
              <p className="receipt-note" style={{ marginTop: "20px" }}>
                Payment pay_29c3d16a004e4af095458516afd88106 · Kite request
                wallet_send_req_01a1c2bb-fe2e-7bc7-9e4b-2aaffbaa36d8 ·
                Milestone ms_9137b9edc58b453fae0468ec476b700e
              </p>
            </article>
          </div>
          <Link className="text-link" href="/console">
            ← Back to the console
          </Link>
        </div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="wrap" style={{ paddingTop: "48px" }}>
        <div className="error-box">{error}</div>
        <Link className="text-link" href="/console">
          ← Back to the console
        </Link>
      </div>
    );
  }

  if (!data) {
    return <div className="wrap loading-block">Loading the receipt…</div>;
  }

  const final = data.verdict?.final_decision;
  const released = data.payment?.status === "settled";
  const stamp = released
    ? { tone: "green" as const, label: "Released" }
    : final === "bounce"
      ? { tone: "red" as const, label: "Blocked" }
      : final === "review"
        ? { tone: "amber" as const, label: "Held" }
        : { tone: "ink" as const, label: "Pending" };
  const settled = data.payment?.status === "settled";
  const moved = settled ? data.payment?.amount_cents ?? 0 : 0;

  return (
    <div className="receipt-page">
      <div className="wrap">
        <div className="breadcrumb">
          <Link href="/console">Console</Link>
          <span>/</span>
          <span>Receipt</span>
          <span>/</span>
          <span>{data.receipt.slug}</span>
        </div>

        <div className="receipt-wrap">
          <article className="receipt">
            <header className="receipt-top">
              <div>
                <div className="receipt-kicker">Tranche / proof receipt</div>
                <h1 className="receipt-title">
                  {released
                    ? "Payment released."
                    : stamp.label === "Blocked"
                      ? "Payment blocked."
                      : "Payment held."}
                </h1>
              </div>
              <div className="receipt-meta">
                <div>Receipt {data.receipt.slug}</div>
                <div>{dateTime(data.receipt.created_at)}</div>
                <div>{data.milestone.program_name}</div>
                <Stamp tone={stamp.tone}>{stamp.label}</Stamp>
              </div>
            </header>

            <div className="receipt-grid">
              <div>
                <div className="receipt-label">Amount moved</div>
                <div className="receipt-amount">
                  {(moved / 100).toLocaleString("en-US", {
                    minimumFractionDigits: 2,
                    maximumFractionDigits: 2,
                  })}
                  <small>{data.milestone.currency}</small>
                </div>
                <p className="receipt-note" style={{ marginTop: "10px" }}>
                  {settled
                    ? "Settled through the recorded rail. The reference below is the settlement instruction."
                    : "No funds moved. The acceptance policy did not release this tranche."}
                </p>
              </div>
              <div>
                <div className="receipt-label">Milestone</div>
                <div className="receipt-value">{data.milestone.title}</div>
                <div className="receipt-label" style={{ marginTop: "14px" }}>
                  Builder
                </div>
                <div className="receipt-value">{data.milestone.builder}</div>
                <div className="receipt-label" style={{ marginTop: "14px" }}>
                  Final decision
                </div>
                <div className="receipt-value">
                  {released && final === "review"
                    ? "review → released"
                    : decisionLabel(final)}{" "}
                  · assurance {data.verdict?.assurance ?? "n/a"}
                </div>
              </div>
            </div>

            <section className="receipt-section">
              <div className="receipt-section-title">Scope · criteria agreed before work</div>
              <p className="receipt-value">{data.milestone.criteria}</p>
            </section>

            <section className="receipt-section">
              <div className="receipt-section-title">Evidence</div>
              <div className="receipt-grid" style={{ padding: 0, border: 0 }}>
                <div>
                  <div className="receipt-label">Claim</div>
                  <p className="receipt-value">“{data.submission.evidence.claim}”</p>
                </div>
                <div>
                  <div className="receipt-label">Sources</div>
                  <div className="evidence-links">
                    <div>
                      <span>Repository</span>
                      <a
                        href={data.submission.evidence.repo_url}
                        target="_blank"
                        rel="noreferrer"
                      >
                        {data.submission.evidence.repo_url}
                      </a>
                    </div>
                    <div>
                      <span>Demo</span>
                      <a
                        href={data.submission.evidence.demo_url}
                        target="_blank"
                        rel="noreferrer"
                      >
                        {data.submission.evidence.demo_url}
                      </a>
                    </div>
                  </div>
                  <div className="hash-line">
                    SHA-256 {data.submission.evidence_hash}
                  </div>
                </div>
              </div>
            </section>

            <section className="receipt-section">
              <div className="receipt-section-title">Acceptance trace</div>
              <table className="receipt-table">
                <thead>
                  <tr>
                    <th>Node</th>
                    <th>Kind</th>
                    <th>Result</th>
                    <th>Latency</th>
                    <th>Cost</th>
                  </tr>
                </thead>
                <tbody>
                  {data.node_runs.map((node) => (
                    <tr key={node.id}>
                      <td>
                        {node.label}
                        <div style={{ color: "var(--muted)", marginTop: "2px" }}>
                          {node.detail}
                        </div>
                      </td>
                      <td className="mono">{node.kind}</td>
                      <td className="mono" style={{ textTransform: "uppercase" }}>
                        {node.status}
                      </td>
                      <td className="mono">{node.latency_ms ? `${node.latency_ms} ms` : "—"}</td>
                      <td className="mono">
                        {node.cost_usd ? `$${node.cost_usd.toFixed(4)}` : "$0.0000"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
              <div className="hash-line">Graph SHA-256 · {data.graph_hash}</div>
            </section>

            <section className="receipt-section">
              <div className="receipt-section-title">Verdicts</div>
              <div className="verdict-grid">
                <div className="verdict-col">
                  <div className="verdict-head">
                    <span>SERV Reasoning</span>
                    <span>{data.verdict?.serv.engine ?? "not run"}</span>
                  </div>
                  <div className="decision-line">
                    <span className={`decision ${data.verdict?.serv.decision ?? "review"}`}>
                      {data.verdict?.serv.decision ?? "not run"}
                    </span>
                    <span className="score">{data.verdict?.serv.score ?? 0}/100</span>
                  </div>
                  <p className="verdict-summary">
                    {data.verdict?.serv.summary ?? "No reasoning verdict was recorded."}
                  </p>
                  <ul className="reasons">
                    {(data.verdict?.serv.reasons ?? []).map((reason, index) => (
                      <li key={index}>{reason}</li>
                    ))}
                  </ul>
                </div>
                  {(() => {
                    const run = data.node_runs.find((n) => n.node_id === "review");
                    let out: any = null;
                    try { out = run?.output_json ? JSON.parse(run.output_json) : null; } catch { out = null; }
                    const gp = out?.graph_policy;
                    if (!out?.graph_id && !gp?.graph_id) return null;
                    return (
                      <ul className="reasons" style={{ marginTop: "10px" }}>
                        {out?.graph_id ? <li>Verification graph: {out.graph_id}</li> : null}
                        {gp?.graph_id ? <li>Policy graph: {gp.graph_id} — {gp.final_decision}{gp.agreement ? ` (${gp.agreement}, rust: ${gp.rust_final_decision ?? "?"})` : " (advisory)"}</li> : null}
                        {gp?.reason ? <li>Policy: {gp.reason}</li> : null}
                      </ul>
                    );
                  })()}
                <div className="verdict-col">
                  <div className="verdict-head">
                    <span>Independent judge</span>
                    <span>{data.verdict?.independent.mode ?? "not run"}</span>
                  </div>
                  <div className="decision-line">
                    <span
                      className={`decision ${
                        data.verdict?.independent.mode === "judge_api" &&
                        data.verdict?.independent.status === "settled"
                          ? (data.verdict?.independent.decision ?? "review")
                          : "advisory"
                      }`}
                    >
                      {data.verdict?.independent.mode === "judge_api" &&
                      data.verdict?.independent.status === "settled"
                        ? (data.verdict?.independent.decision ?? data.verdict?.independent.status)
                        : "advisory"}
                    </span>
                    <span className="score">
                      {data.verdict?.independent.mode === "judge_api" &&
                      data.verdict?.independent.status === "settled" &&
                      data.verdict?.independent.score !== null &&
                      data.verdict?.independent.score !== undefined
                        ? `${data.verdict.independent.score}/100`
                        : "not counted"}
                    </span>
                  </div>
                  <p className="verdict-summary">
                    {data.verdict?.independent.critique ?? "No independent critique was returned."}
                  </p>
                  <ul className="reasons">
                    <li>Status: {data.verdict?.independent.status ?? "not run"}</li>
                    <li>Confidence: {data.verdict?.independent.confidence ?? "not reported"}</li>
                    <li>Eval: {data.verdict?.independent.eval_id ?? "not issued"}</li>
                    {data.verdict?.independent.cost_usd ? (
                      <li>Judge cost: ${data.verdict.independent.cost_usd.toFixed(4)}</li>
                    ) : null}
                  </ul>
                </div>
              </div>
            </section>

            <section className="receipt-section">
              <div className="receipt-section-title">Settlement</div>
              {data.payment ? (
                <div className="receipt-grid" style={{ padding: 0, border: 0 }}>
                  <div>
                    <div className="receipt-label">Rail / status</div>
                    <div className="receipt-value">
                      {data.payment.rail} · {data.payment.status}
                    </div>
                    <div className="receipt-label" style={{ marginTop: "12px" }}>
                      Reference
                    </div>
                    <div className="receipt-value mono" style={{ fontSize: "11px" }}>
                      {data.payment.explorer_url ? (
                        <a href={data.payment.explorer_url} target="_blank" rel="noreferrer">
                          {data.payment.tx_ref} ↗
                        </a>
                      ) : (
                        data.payment.tx_ref ?? "not issued"
                      )}
                    </div>
                  </div>
                  <div>
                    <div className="receipt-label">Operator note</div>
                    <p className="receipt-note">{data.payment.note}</p>
                  </div>
                </div>
              ) : (
                <p className="receipt-note">No settlement instruction was recorded.</p>
              )}
            </section>

            {data.proof ? (
              <section className="receipt-section">
                <div className="receipt-section-title">Portable proof · verification cost</div>
                <div className="receipt-grid" style={{ padding: 0, border: 0 }}>
                  <div>
                    <div className="receipt-label">Proof hash (SHA-256 fingerprint)</div>
                    <div className="receipt-value mono" style={{ fontSize: "11px", wordBreak: "break-all" }}>
                      {data.proof.proof_hash}
                    </div>
                    <p className="receipt-note" style={{ marginTop: "8px" }}>
                      Integrity fingerprint over the verdict, evidence/graph hashes,
                      settlement, and costs ({data.proof.schema}). Not a signature.
                      Download the JSON to carry this proof to another program.
                    </p>
                  </div>
                  <div>
                    <div className="receipt-label">Total verification cost</div>
                    <div className="receipt-value">
                      ${data.proof.costs_usd.total.toFixed(4)}
                    </div>
                    <ul className="reasons" style={{ marginTop: "8px" }}>
                      <li>SERV review (chained graphs): ${data.proof.costs_usd.serv_review.toFixed(4)}</li>
                      <li>Independent judge: ${data.proof.costs_usd.independent_judge.toFixed(4)}</li>
                      <li>Kite x402 evidence: ${(data.proof.costs_usd.kite_x402 ?? 0).toFixed(4)}</li>
                      <li>Script nodes: $0.0000 (deterministic code)</li>
                    </ul>
                    {data.proof.verification ? (
                      <ul className="reasons" style={{ marginTop: "8px" }}>
                        <li>
                          Verification: {data.proof.verification.mode} · budget $
                          {(data.proof.verification.budget_micros / 1_000_000).toFixed(4)} ·
                          spent ${(data.proof.verification.spent_micros / 1_000_000).toFixed(4)}
                        </li>
                        <li>
                          Checkpoints:{" "}
                          {
                            data.proof.verification.checkpoints.filter(
                              (c) => c.status === "passed",
                            ).length
                          }
                          /{data.proof.verification.checkpoints.length} passed
                        </li>
                      </ul>
                    ) : null}
                  </div>
                </div>
                <div className="receipt-actions" style={{ marginTop: "14px" }}>
                  <button
                    className="button small"
                    onClick={() => {
                      const blob = new Blob([JSON.stringify(data.proof, null, 2)], {
                        type: "application/json",
                      });
                      const url = URL.createObjectURL(blob);
                      const a = document.createElement("a");
                      a.href = url;
                      a.download = `tranche-proof-${data.receipt.slug}.json`;
                      a.click();
                      URL.revokeObjectURL(url);
                    }}
                  >
                    Download proof JSON
                  </button>
                  <button
                    className="button small ghost"
                    onClick={async () => {
                      const link = `${window.location.origin}/api/receipts/${data.receipt.slug}/proof`;
                      try {
                        await navigator.clipboard.writeText(link);
                        setCopied(true);
                        window.setTimeout(() => setCopied(false), 2000);
                      } catch {
                        window.prompt("Copy the proof link:", link);
                      }
                    }}
                  >
                    {copied ? "Proof link copied" : "Copy proof link"}
                  </button>
                </div>
              </section>
            ) : null}

            <footer className="receipt-foot">
              <p className="receipt-note">
                This receipt records an acceptance decision. Script nodes ran as
                deterministic code. The reasoning verdict was produced by SERV Reasoning. The independent
                verdict was requested from the configured judge provider. The release
                policy is enforced in Rust and is not controlled by the model. Evidence is identified by SHA-256. Engine modes and the
                payment rail are labeled exactly as configured at verification
                time.
              </p>
              <div className="receipt-actions">
                <button className="button small ghost" onClick={() => window.print()}>
                  Print receipt
                </button>
                <Link className="button small" href="/console">
                  Release room
                </Link>
              </div>
            </footer>
          </article>
        </div>

        <div className="anatomy-notes" style={{ marginTop: "22px" }}>
          <span>Receipt {shortHash(data.receipt.id, 8)}</span>
          <span>Graph v{data.graph.version}</span>
          <span>{data.node_runs.length} nodes recorded</span>
        </div>
      </div>
    </div>
  );
}

export default function ReceiptPage() {
  return (
    <Suspense fallback={<div className="wrap loading-block">Loading the receipt…</div>}>
      <ReceiptInner />
    </Suspense>
  );
}
