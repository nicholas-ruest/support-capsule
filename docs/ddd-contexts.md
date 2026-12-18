# Domain model and context map

| # | Bounded context | Ubiquitous language | Aggregate / consistency boundary | Core invariants | Domain event | Port / anti-corruption boundary | Code and proof |
|---:|---|---|---|---|---|---|---|
| 1 | Intake | bundle, accepted input, rejection | `capsule_ingest::AcceptedInput` | nonempty UTF-8, ≤256 KiB, ≤2,000 lines, no NUL | `IntakeEvent` | `TextInputPort` / `LocalIntake` | `rejects_binary_without_losing_prior_state` |
| 2 | Format classification | JSONL, logfmt, plain, raw line | `capsule_format::EventBatch` | one format per batch; malformed JSONL fails closed | `FormatEvent` | `FormatProbePort` / `LocalFormatProbe` | `rejects_malformed_json` |
| 3 | Segmentation/admission | window, overlap, boundary | `capsule_chunk::ChunkSession` | UTF-8 boundaries, complete coverage, 64-byte overlap, cancellation | `SegmentationEvent` | `FastPiiPort` / `LocalFastPii` | `overlap_recovers_boundary_context`, `cancelled_session_releases_planned_work` |
| 4 | Sensitive-data detection | finding, entity class, detector | `capsule_detect::FindingSet` | bounded classes, source offsets, deterministic ordering | `DetectionEvent` | `SdsDetectorPort` / `LocalSdsDetector` | `secondary_validator_rejects_impossible_ipv4` |
| 5 | Entity registry | identity, occurrence, pseudonym | `capsule_classify::EntityRegistry` | same original+kind maps once before salt-scoped projection | `RegistryEvent` | `EntityRegistryPort` / `LocalEntityRegistry` | `merges_repeated_identity` |
| 6 | Transformation policy | replace, abstain, accepted state | `capsule_policy::TransformPlan` | low confidence blocks export; descending offset application | `TransformEvent` | `PolicyPort` / `LocalPolicy` | `low_confidence_abstains` and app eligibility test |
| 7 | Event semantics | arrival order, ECS field, event edge | `capsule_ecs::EventSemantics` | timestamps never reorder arrival; unknown diagnostic fields remain in sanitized text | `SemanticsEvent` | `EcsPort` / `LocalEcs` | `preserves_arrival_not_untrusted_timestamp` |
| 8 | Causal braid | lane, node, repeated entity | `capsule_braid::BraidAggregate` | one stable lane per entity; nodes reference arrival ordinals | `BraidEvent` | `RashTimelinePort` / `LocalRashTimeline` | `one_lane_per_identity` and browser SVG |
| 9 | Evidence/receipts | digest, DAG root, manifest, replay | `capsule_replay::ReceiptAggregate` | strict schema; public payload, manifest, and frames agree | `ReceiptEvent` | `ReceiptPort` / `LocalReceiptVerifier` | `replay_rejects_changed_public_payload`, forged-state E2E |
| 10 | Export/transport | capsule, frame, last accepted state | `capsule_export::ExportAggregate` | only ready state downloads; frames bounded/indexed/digested; raw not persisted | `ExportEvent` | `ExportPort` / `LocalExport` | authorization unit test, download/privacy E2E |

Context map: Intake → Format → Segmentation → Detection → Entity Registry → Transformation. Event Semantics is upstream of Causal Braid. Transformation and Causal Braid both feed Evidence/Receipts, which feeds Export/Transport. Enterprise and Ruvnet adapters are anti-corruption layers; their names do not enter core domain types.
