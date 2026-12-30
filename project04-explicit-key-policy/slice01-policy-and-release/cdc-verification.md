# CDC independent verification

2026.12.30, CDC context `/root/cdc`, two-contributor Autonomous arrangement. CC authored e8a11b2; primary oversight authored only fe073a5 release metadata. CDC authored neither source change. Review target is exact `fe073a513738ad5d8650089828e1284a6bec4c88`, package SHA256 `f5dcc0c290877543c29e87c7c4f5813996eceee11caf8c86b2a69b6897484bbd`.

## Reproduced evidence

CDC read the complete actual e8a11b2 diffs for all ten CC files, the full new public API tests, CLI test additions and actual fe073a5 AGENTS/manifest/lock diff. Both required trailers are present and version delta is only Fermata 0.3.0→0.3.1; dependency requirements/resolution are unchanged. Source was clean at inspection.

CDC extracted `git archive fe073a513738ad5d8650089828e1284a6bec4c88` to `/private/tmp/fermata-p04.M5JWC05B/cdc/archive`. With Rust/Cargo 1.95.0, `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/private/tmp/fermata-p04.M5JWC05B/cdc/archive-target cargo test --workspace --locked --no-default-features` exited 0. Actual populations: 4,101 library tests; 15 CLI import, 3 CLI output, 6 conversion bounds and 5 public key-policy tests; 63 doctests passed and 16 inherited doctests ignored. No new ignored test or warning. Original `/private/tmp/fermata-p04.M5JWC05B/cdc/archive-test.log`.

CDC independently read actual crate bytes at `/private/tmp/fermata-p04.M5JWC05B/release-target/package/fermata-0.3.1.crate`, recomputed SHA256 and 478,834 bytes, and counted all 99 regular files. All 91 packaged Rust source/test files equal the pinned archive bytes. README equals root README; Cargo.toml.orig equals the original crate manifest. `.cargo_vcs_info.json` names the exact fe073a5 SHA and `crates/fermata` path with no dirty flag. Normalized manifest has version 0.3.1, edition 2024, rust-version 1.85, registry verovioxide 0.3, no default features and the actual CLI/test targets.

CDC extracted the actual crate to `/private/tmp/fermata-p04.M5JWC05B/cdc/extracted/fermata-0.3.1`. `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=/private/tmp/fermata-p04.M5JWC05B/cdc/crate-target cargo test --locked --no-default-features` exited 0 with the same complete 4,101 + 29 + 63 passing population and 16 inherited doctest ignores. This uses a separate target from the archive and all implementer/oversight targets. Original `cdc/crate-test.log`.

## Contract review and rows

S001–S006 are reproduced. The policy is non-exhaustive, defaults to C major, and adds no CompileOptions field. Root targets share policy-aware IR. Existing source compilation delegates through the same source context with validate=true, preserving diagnostics. Public legacy score/part functions remain default wrappers. A single fallback key-list selection handles synthesized/partial openings while leaving explicit keys, later order and per-part state unchanged. No serializer stripping or new cancellation was introduced. CLI Option records flag presence; structural conflict rejects before input/output and structural success never invokes compilation. Editable import changes only the rebuilding compiler call; exact verify remains intact.

Tests discriminate legacy/explicit-only behavior through typed key values, other attribute defaults, later/mid-measure order, part isolation, empty inputs and exact diagnostic values. Real subprocess tests cover actual CLI flags, files, loss rejection and preserved destinations. Existing CLI stream tests passed in both independently built archives. These exercise the caller boundary rather than a mock of the policy.

AP-01 through AP-20 were reviewed against the delta. Applicable AP-02/AP-09/AP-10 support borrowed input, fallible errors and named policy. No new production unwrap, unsafe, synchronization, smart-pointer API, panic or avoidable clone was introduced. TD-07 applies to the new enum, not the compatibility-sensitive existing struct. API-08 supports the explicit policy parameter. Public additions have documentation and the root example is exercised as a doctest.

S007 is corroborated by inspected oversight original `gate.log`, strict docs/lint/default/all-feature/release/MSRV logs and newer-meter TOTAL row. Oversight is independent of the CC implementation. Native lines 96.36% and current-meter lines 95.41% exceed 95%; region/function percentages are not substituted for lines. Render is separately checked, with no render-coverage claim. CDC's full archive/crate default suites independently reproduce the packaged implementation; CDC did not rerun instrumentation/MSRV/render and does not relabel oversight runs as its own.

S008 is reproduced at the actual source/archive/crate boundary. Oversight additionally reproduced installation, release/debug builds, baseline parity, all traditional keys and the external XML/MIDI consumer. CDC inspected actual original log summaries and package metadata; those larger runs remain attributed to oversight. Dry-run and isolated install advisory notices are expected tooling outcomes, not unresolved compiler warnings.

S009 is accepted. Nine opening rows remain accounted for. The report accurately bubbles to a one-slice project, retains publication hold and has one requested audience artifact. Issued prompt is preserved; there were no implementation review refinements. The incomplete pre-edit intake is an explicit process deviation, not retrospectively certified by passing tests. Corrective read-only review is complete as recorded below.

## Final closing acknowledgment

After the initial review cutoff above, CDC read CC's actual corrective return. It records complete bounded guide/cli_output reads, a read-only source/test review and no material issue. This is attested post-hoc self-review, not retroactive pre-edit compliance. No source or acceptance criterion changed. CDC's independent source/behavior evidence remains applicable. The slice retrospective is complete and all nine S001–S009 rows are done; parent oversight planning/composition is separately accepted in P004. CDC cleared oversight's authorized local tag at the exact reviewed SHA. This acknowledgment records completion after the initial code/package review.

## Verdict

Actual implementation, archive, package and slice close accepted within the stated behavior and feature limits; no source defect found. S001–S009 done. Oversight independently accepted CDC-authored parent composition in P004. Operator acceptance P005 remains open. No external action or publication is authorized by this verdict.
