# 🫧 Support Capsule

**Share the failure. Keep the people private.**

Support Capsule is a no-login, local-first Rust/WASM application for engineers and support teams who need to share runtime evidence without destroying the relationships that make a failure diagnosable. Paste bounded JSONL, logfmt, or plain logs; inspect a pseudonymous entity/event braid; then export a receipt-bearing sanitized capsule. Raw input never leaves the tab and is never written to browser storage.

![Support Capsule workflow](docs/assets/workflow.svg)

## Enterprise-company integrations

| Project | Maintainer | License | Pin | Runtime/build role | Executed location | Success and rejection proof | Capability lost if removed |
|---|---|---|---|---|---|---|---|
| [FastPII](https://github.com/intel/FastPII) | Intel | Apache-2.0 | v0.3.2 · `e15f76eb0170725071dcd80d89265a09a9ce1622` | Fresh overlapping long-document chunk/admission semantics; constrained supported entity classes | `capsule-chunk`, called by `capsule-detect` | UTF-8 boundary and overlap tests; empty/zero work rejects | Long lines would be truncated or boundary entities missed |
| [dd-sensitive-data-scanner](https://github.com/DataDog/dd-sensitive-data-scanner) | Datadog | Apache-2.0 | main snapshot · `01c4163759b79904b68d31bed8b77106a6d634ab` | Rule engine semantics: regex matching, contextual classes, deterministic secondary validation boundary | `capsule-detect` | email/token success and benign rejection tests | No executable sensitive-span detector |
| [Elastic Common Schema](https://github.com/elastic/ecs) | Elastic | Apache-2.0 | main snapshot · `e9cbdb78010b7d3685bc9f804ca94c5549d4edb8` | Normalizes timestamp, level, and message fields without rewriting event order | `capsule-ecs` | level mapping test; unknown diagnostic fields remain in sanitized text | The braid and sanitized text lose portable diagnostic semantics |

## Official Ruvnet integrations

| Project | Maintainer | License | Pin | Runtime role | Executed location | Success and rejection proof | Capability lost if removed |
|---|---|---|---|---|---|---|---|
| [QuDAG](https://github.com/ruvnet/QuDAG) | Ruvnet | MIT | main snapshot · `b53466814554737c93f916d458783f7dff6c8acd` | Source-derived deterministic parent-ordered content DAG for source, output, and private-vault digests | `capsule-qudag` → `capsule-artifact` | tamper changes root; replay rejects modified output | No tamper-evident capsule receipt |
| [Rash](https://github.com/ruvnet/Rash) | Ruvnet | MIT | main snapshot · `e84ba13dd97b67bfb6f3eef07df6a8831348b4c2` | Source-derived stable-lane animation state for repeated entities across arrival-ordered events | `capsule-braid`, rendered by `src/main.ts` | one-lane-per-identity test; reduced-motion browser path | No inspectable causal/entity braid |
| [rvQR](https://github.com/ruvnet/rvQR) | Ruvnet | MIT | main snapshot · `5632240501685d4d37c11565b18767a37c490e4c` | Source-derived indexed, bounded transfer frames for offline manifest handoff | `capsule-qr` | out-of-order success; duplicate, digest, oversize, and excessive-count rejection | No bounded offline transfer manifest |

These are bounded source-derived adapters, not claims of upstream runtime equivalence. The application ships no Intel model weights and does not execute the upstream C++/Go/ActionScript stacks.

![Detection and entity registry](docs/assets/detection.svg)

## Why use it

A normal redactor can erase the very evidence support needs: whether the same user appeared before and after a retry, whether one IP crossed services, or whether a credential-shaped value recurred. Support Capsule replaces each supported identity consistently, preserves arrival order and ECS-style event fields, and shows those relationships before export.

The default export is deliberately non-reversible. The browser computes only a digest of the ephemeral mapping; it never stores the raw mapping or input. Failed rescans preserve the last accepted capsule.

## Customer journey

1. Paste or load a bounded support log.
2. Rust/WASM classifies the format, normalizes event semantics, detects supported spans, and creates stable per-session pseudonyms.
3. Inspect the animated braid and sanitized text.
4. Download the JSON capsule with a QuDAG-style manifest, replay receipt, and rvQR-style transfer frames.
5. Reload to restore only the last sanitized capsule.

![Verified desktop product state](docs/assets/desktop.png)

![Verified mobile product state](docs/assets/mobile.png)

![Receipt chain](docs/assets/receipt.svg)

## Frontier mechanism and measured ablation

Intel released FastPII v0.3.2 on 2026-12-17, exposing a public Xeon-oriented inference runtime with long-document chunking, request admission/cancellation, packed batching, constrained decoding, HTTP service, and worker/scheduler contracts. Support Capsule implements only the browser-relevant invariants: bounded admission, overlapping UTF-8-safe windows, constrained entity classes, stable fusion, and explicit fail-closed parsing. It does **not** claim FastPII model accuracy or hardware equivalence.

Preregistered held-out thresholds: at least +15 percentage points recall over regex-only independent short-line masking; zero known sensitive strings in accepted exports; 100% repeated-identity consistency; 100% event-edge preservation; manual-review rate at most 20%.

| Corpus | Baseline recall | Candidate recall | Gain | Raw leaks | Identity mismatches | Event-edge mismatches |
|---|---:|---:|---:|---:|---:|---:|
| 36 disjoint authored JSONL/logfmt/plain fixtures | 83.33% | 100% | +16.67 points | 0 | 0 | 0 |

Calibration uses seeds 0–11 and is sealed by SHA-256 `f00d1651da77aee157cc2c4d1dcb00a459e3945b1cfac6141e9aca74e5e979dc`; evaluation uses seeds 100–135 and is separately sealed by `e4457cc5fc0e72085f0ba04d3bdbbb8f3a97d68b0c92e1e7c37869558585f797`. Scoring matches exact event, class, and original value before originals are discarded. The baseline runs the same rules and validators without overlap or an entity registry. Candidate precision was 100%. These small authored fixtures test mechanism behavior, not real-world PII coverage, anonymity, re-identification resistance, or production security.

![Offline transfer frames](docs/assets/transfer.svg)

## Architecture

```text
untrusted text
  → intake → format → overlapping chunks → detectors → entity registry
  → policy → pseudonym transform → ECS/timeline → causal braid
  → QuDAG receipt → capsule manifest → transfer frames
                                      ↘ Rust/WASM → thin TypeScript view
```

The workspace has 24 first-party crates: 23 production crates plus one isolated benchmark crate. Ten bounded contexts and 25 accepted ADRs map every outcome to code and tests; machine-readable inventories live in `inventories/`.

## Verification

Prerequisites: Rust 1.85, Node 22, wasm-pack 0.15.1, and a Chromium Playwright browser.

```bash
./scripts/validate.sh
```

The fixed gate runs format, warning-denied all-target/all-feature Clippy, all-feature tests, release build, warning-free docs, packaging, forbidden-unsafe scan, RustSec, held-out benchmark, fresh WASM generation, frozen frontend install, strict typecheck/lint, unit tests, production build/audit, inventory/SVG validation, and desktop/mobile browser journeys.

## Privacy and security

- All parsing and transformation happen in local Rust/WASM.
- Input is bounded to 256 KiB, 2,000 lines, UTF-8 text, and three explicit formats.
- Raw input and the ephemeral original→pseudonym map are not persisted.
- Only sanitized state is stored for restart recovery.
- A receipt detects accidental capsule changes; it is neither an authenticity signature nor proof that every sensitive value was found.
- Deterministic pseudonyms are scoped by the provided salt and should not be reused as cross-project identities.
- Downloaded capsules still require human review before external sharing.

## Limits and non-claims

Support Capsule is not an anonymity system, DLP certification, legal/compliance decision, secret scanner guarantee, production FastPII deployment, or proof that a person cannot be re-identified. Supported detectors currently cover email, IPv4, North American-style phone numbers, and a bounded token form. Names, postal addresses, account-specific identifiers, Unicode confusables, encoded values, and context-dependent secrets can be missed. The benchmark is synthetic and small. Optical frames are text framing metadata, not camera-tested QR images.

## License

First-party code and assets are MIT licensed. Third-party projects retain their original licenses. Copyright © 2026 Nicholas Ruest.
