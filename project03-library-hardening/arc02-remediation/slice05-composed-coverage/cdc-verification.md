# Integrated repair verification — 2026.12.28

Independent reviewer CDC; source integrator and runtime/tooling/metadata author primary oversight. Exact source 7a8097c9be1e48b2159170f2ab14b90e53fee6d3, immutable git archive /private/tmp/fermata-cdc-composed.tqmp2p76. A new target belongs only to this snapshot. Offline cached dependencies, CARGO_BUILD_JOBS=2; ordinary target, coverage target and each installed-MSRV target separate. No changing source worktree/index, inherited build success or remote mutation used. This corrects the earlier cross-archive cache isolation weakness recorded in A/B reviews.

## Independent evidence

| Check | Actual outcome |
|---|---|
| make help then make test | 4,078 all-feature library; 9 import, 3 output, 6 conversion integration; 62 doctests passed, 16 ignored; binary has 0 unit tests |
| make lint | All-feature/all-target warnings-denied Clippy and formatting passed |
| RUSTDOCFLAGS=-D warnings cargo doc --locked --workspace --no-deps --all-features | Passed |
| cargo build --locked --workspace --all-features | Passed; public-smoke.py then passed all 14 JSON topics, README scale, byte-equal editable roundtrip, structural output, 320-division triplets and invalid/lossy controls |
| make coverage, separate new target | Passed enforced 95% gate; 71,119 library lines, 3,206 missed, 95.49%; no-default library tests 4,079 |
| cargo +1.85.0 check --locked --workspace --no-default-features | Passed on installed compiler, fresh dedicated target; no installation |
| cargo +1.87.0 check --locked --workspace --all-features | Passed on installed compiler, fresh dedicated target; no installation |
| cargo package --locked --offline -p fermata | Actual 0.2.0 development-baseline crate packaged and verified/compiled successfully, 97 files |

All commands used CARGO_NET_OFFLINE=true and CARGO_TARGET_DIR under the exact snapshot. [Actual native receipts](artifacts/cdc-native-gates.json), [observed output summaries](artifacts/cdc-check-summary.txt) and [root/package receipt](artifacts/cdc-composition-receipt.json) retain results. The package SHA-256 is in that receipt. Checked actual archive: README and both package-local licenses match source bytes; MIT matches the original root LICENSE; import source and integration tests are present. An initial inspection-script path assumed root license filenames, failed, then was corrected to package-local paths; no package/source fault was inferred. Arc03 must verify a fresh versioned 0.3.0 artifact, not relabel this crate.

## Source and root composition

Independently compared A a030186 to integration 94253fe on lang/ir/lib/parser paths and B 37ca054 to 5a5d379 on musicxml/sexpr/conversion test paths: no difference. Shared foundations were integrated once; primary's actual identity/integration review is retained as [primary evidence](artifacts/primary-integration-review.md), separate from CDC execution. Tooling/manifest/workflow/license inputs remain identical between accepted b277224 and 7a8097c, so the prior inert Dash/Bash/failure/installer checks retain relevance. Fresh MSRV, strict docs, package and coverage evidence above additionally exercise the actual integrated source.

Read 28b9e76 import/main/README/tests and 7a8097c printer/typed converters/fidelity tests, plus the test-only 10cfc9b REPL increment. Editable import builds conservative notation, recompiles and compares ordered XML events before opening output; checked u128 duration cross-products compare exact elapsed timing under changed divisions. Unsupported or omitted XML fails before writing; structural mode retains the prior inspection route. Independent process tests exercise names/escaping/chronology, chords/rests/tuplets, scaling, malformed boundaries and an unchanged destination on rejection. Conservative refusal of merely equivalent XML is documented, not hidden loss.

Metadata supplements now preserve the exact previously deferred movement, part display/group, MIDI device, note playback/layout and typed editorial witnesses. Independent supplied nondefault values/XML shapes protect these paths; source is not accepted merely because symmetric roundtrips or line counts pass. Applicable review rules AP-06/AP-09, ID-13/ID-28, EH-01–04 and CLI-56 remain satisfied within scoped contracts. Two executable printer doctests replace two historical ignores; 16 still ignored are disclosed.

Independently parsed the canonical audit-index root column and primary repair-map groups: 42 IDs on each side, no duplicate or missing ID, equal sets. Inspected named repairs and actual final source/test deltas against that map. All 42 accepted roots have a disposition and independently reproduced affected/integrated evidence; the B005/FER-B-006/010 metadata reentry and OPS-04 actual coverage obligation now close here. RUN-01 completes Slice03. Parent scratch/earlier combined counts remain attributed historical observations and are not relabelled as these executions.

## Acceptance and limits

C001–C006 accepted for this exact candidate. Primary integration/oversight evidence plus actual CDC source/gate review provide composition; neither reviewer impersonates the other. No unresolved accepted audit root, warning or coverage shortfall remains. This is bounded repair acceptance: not full MusicXML conformance, native terminal appearance, broad performance evidence, every host platform or render line coverage. The no-default library metric does not measure CLI/render coverage; those have the separate tests/build evidence above. Local version remains 0.2.0 here. Arc03 local 0.3.0 preparation may proceed; publication, main merge and remote tag push stay held.

Record formatting: copied primary gate log and portable smoke source have trailing whitespace/extra final blank lines normalized only; observed command results and executable semantics are unchanged.
