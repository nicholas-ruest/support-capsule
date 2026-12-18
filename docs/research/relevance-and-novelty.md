# Relevance, rotation, and novelty brief — 2026-12-17

## Plain-language need

Engineers and support teams repeatedly need to share runtime evidence with vendors and collaborators, but raw logs can expose people and secrets while naive redaction destroys the repeated identities and event relationships needed to diagnose the failure.

## Dated evidence signals

1. 2026-12-17: Intel released FastPII v0.3.2, its initial public PII inference runtime boundary, including long-document chunking, constrained decoding, admission, cancellation, service, and worker/scheduler contracts.
2. 2026-12-17: the authenticated account showed continued same-day work on Graphwind and Skillspan after both builds produced CI, browser, and runtime evidence that must be shared safely.
3. 2026-12-16: active Cognitum Cogs work and multiple Ruflo UI worktrees show recurring cross-team debug/support evidence handling.
4. 2026-12-17: Microsoft debugpy 2.0.0a1 and Google OSV-Scanner 2.8.0 releases independently reinforce modern debugging and reproducible support-inventory pressure; neither alone solves safe evidence handoff.

## Three relevance candidates

| Candidate | Target user and recurring decision | Failure today | Action enabled | Relevance /30 | Pain /20 | Repeat /15 | Outcome /15 | Integration /10 | Feasible /10 | Total |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| Support Capsule | Cognitum/Ruflo operators and enterprise support engineers deciding what runtime evidence is safe and still useful to share | Raw logs leak identities/secrets; blanket redaction severs diagnostic links | Build and inspect a referentially consistent sanitized support capsule | 27 | 18 | 14 | 13 | 9 | 9 | **90** |
| Schema Relay | MCP/API builders deciding how to repair a client after an OpenAPI change | Generated clients drift and fail closed | Preview a bounded spec-to-client repair | 24 | 16 | 12 | 12 | 8 | 8 | 80 |
| Private Slice | Data teams deciding which table slice can leave a protected environment | Samples expose PII or lose analytical joins | Produce a pseudonymous representative slice | 24 | 17 | 13 | 11 | 7 | 8 | 80 |

Support Capsule wins on direct current-work evidence and repeat use. Schema Relay overlaps active product work and uses a cooldown-ineligible Microsoft organization. Private Slice is broader but less directly evidenced today.

## Composition score

Customer value 19/20; originality 16/20; natural composition 18/20; feasibility 18/20; visual experience 9/10; demonstrability 9/10 = **89/100**.

## Independent architect challenge

The reviewer rejected any claim that consistent pseudonymization, reversible vaults, local processing, or log masking is new. It required non-reversible default export, last-accepted-state preservation, explicit source-derived integration boundaries, detector boundary tests, and a staged import→inspect→export workflow. Those changes were adopted before implementation hardening.

## Enterprise discovery set

At least 15 candidates across at least eight recognizable organizations were reviewed: Intel FastPII; Datadog Sensitive Data Scanner; Elastic ECS; Google Differential Privacy; Google OSV-Scanner; Microsoft debugpy; Microsoft Kiota; NVIDIA Structured Data Models; NVIDIA DL Low-Latency Inference; Databricks AppKit; Cloudflare Artifacts SDK; AWS Emulator Evaluation Suite; AWS Secrets Manager Caching Go; Microsoft Quicksand; Intel CrashLog. Google, Microsoft, and NVIDIA were excluded from selection by recent organization cooldown. Grafana Loki was rejected because its AGPL-3.0 license was not selected for this MIT application.

## Ruvnet discovery set

QuDAG, rvQR, Rash, ruvllm, Autogenous, rvm, rvcsi, ARTiifacts, Polymath, and CVE-bench were reviewed. QuDAG, rvQR, and Rash were unused in the success ledger and naturally supply receipt, transfer-frame, and animated causal-braid semantics. ARTiifacts was rejected as too sparse; current Ruflo, RuVector, AgentDB, FACT, Autogenous, and Rune were excluded by exact-project cooldown.

## Fresh frontier derivation

Objective: maximize supported-entity recall while preserving event order and repeated-identity consistency, with no accepted export containing a known sensitive fixture string.

Invariants:

- input admission precedes processing;
- windows overlap by 64 bytes and never split UTF-8;
- only constrained entity classes can be emitted;
- repeated originals under one salt map to one pseudonym;
- replacements apply from the end of a line;
- arrival order, not untrusted timestamp order, is normative;
- a changed source/output changes the content DAG and a changed exported public payload/manifest changes the replay receipt;
- failed input does not replace accepted sanitized state.

Complexity: regex scanning is O(n × r), entity clustering O(f log f), transformation O(n + f log f), and receipt construction O(n), where n is input bytes, r rules, and f findings.

Failure modes: unseen entity classes, identifiers split across lines, Unicode confusables, encoded secrets, overly broad regexes, deterministic-pseudonym linkability, forged UI state, and synthetic-benchmark overfitting.

## Prior-art searches and claim boundary

Searches on 2026-12-17 included: “PII redaction logs local browser identity preserving pseudonymization support bundles,” “Datahone support logs pseudonymisation reversible vault,” “IRI DarkShield consistent pseudonymization logs,” “Microsoft Presidio pseudonymization logs,” GitHub code/repository searches for browser log redaction and offline support bundles, and the official FastPII, Datadog SDS, Elastic ECS, QuDAG, rvQR, and Rash repositories.

Closest products invalidate broad novelty claims: Datahone describes deterministic pseudonyms and a reversible vault for logs; IRI DarkShield describes local consistent masking and machine-readable logs; Microsoft Presidio provides pluggable detection/anonymization. The bounded thesis is narrower: in the searched evidence, no equivalent no-login browser workflow was found that combines cross-line pseudonym identity, an inspectable causal braid, unstable-boundary abstention, tamper-evident capsule replay, and offline transfer framing. This is not a universal negative; product and patent coverage remains incomplete.
