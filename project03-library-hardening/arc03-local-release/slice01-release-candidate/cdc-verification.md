# Local 0.3.0 release verification — 2026.12.28

Source primary; independent reviewer CDC. Final source e1afc622272288bf680aae7fc568aa8f6c9caa5c on project03-hardening. Compared 7a8097c to this candidate: only Cargo.toml/Cargo.lock package version and README installation/timing notes changed. All Rust source, Makefile, workflow, dependency versions and gate policy are identical. README checked-duration references resolve to actual public APIs and describe intentional timing/invariant compatibility. Cargo metadata --locked --offline reports fermata 0.3.0 and optional verovioxide ^0.3 from the registry, with no sibling path. Binary smoke reports 0.3.0. Source index/worktree clean on independent check.

## Exact real artifact

Inspected primary's actual target/package/fermata-0.3.0.crate, copied unmodified to /private/tmp/fermata-cdc-release.isairyds. 98 files, 466,161 bytes, SHA-256 **4a17f45b2412cf3a0cc69ca52250f6976f9097f1f2c12a7edb13ebc28fe45507**. VCS record identifies e1afc62 and crates/fermata, with no dirty flag. Every packaged Rust source/test file, README and both licenses match exact source bytes. Original MIT notice is unchanged from independently reviewed Arc02; normalized manifest/version and registry dependency are coherent. [Artifact receipt](artifacts/cdc-artifact.json) identifies both source and local tag.

Unpacked unchanged crate OUTSIDE archive workspace ancestry at /private/tmp/fermata-cdc-package._p3l8v0z/fermata-0.3.0. Unique new target /private/tmp/fermata-cdc-release.isairyds/target-package; CARGO_BUILD_JOBS=2, CARGO_NET_OFFLINE=true. No source/manifest edit or inherited shared target:

| CDC independent command | Actual result |
|---|---|
| cargo test --locked --offline --all-features | 4,078 library + 9 import + 3 output + 6 conversion integration + 62 doctests passed, 16 ignored; binary 0 unit tests |
| cargo clippy --locked --offline --all-features --all-targets -- -D warnings | Passed |
| RUSTDOCFLAGS=-D warnings cargo doc --locked --offline --no-deps --all-features | Passed |
| Portable public-smoke.py against actual packaged binary | 0.3.0, all 14 JSON topics, README scale, editable/structural conversion, triplets and invalid/lossy cases passed |

Actual [gate receipts](artifacts/cdc-gates.json) and [check summaries](artifacts/cdc-check-summary.txt) retained. Initial harness placement under the archive workspace caused Cargo discovery errors before compilation; the [failed observation](artifacts/cdc-workspace-placement-failure.log) is preserved. Moving the unmodified package outside that ancestry resolved the harness issue; the final commands above are the accepted run. An initial inspector also assumed a clean VCS record has a literal dirty:false field; Cargo omits it. Corrected the check, without changing the artifact. Default metadata omits unused optional packages; registry source was verified in the dependency declaration, not assumed from the default resolved list.

## Native/coverage/MSRV and source-author evidence

CDC independently ran native test/lint/strict docs/95.49% coverage, real offline package and installed 1.85 default/1.87 all-feature checks on 7a8097c in Arc02. Inspected identity of ALL code and gate/dependency inputs allows those behavioral/compiler-floor results to carry here; package version and README are the only delta, separately verified above. Primary additionally reran exact e1afc62 fresh native/no-default/coverage/MSRV gates, optimized all-feature tests and outside-workspace package/default/render checks. Its actual [native log](artifacts/primary-gates-e1afc62.log) and [release log](artifacts/primary-release-e1afc62.log) remain attributed source-author evidence, not relabelled as CDC execution. Both contexts independently succeeded on outside-workspace all-feature/lint/strict-doc/CLI checks. Actual no-default library line result remains 71,119 lines, 3,206 missed, **95.49%**. Render is checked separately; no render line coverage or native terminal appearance claim.

Inspected primary's successful authorized publish --dry-run result: it verified the real package, then explicitly aborted upload due to dry run. Package bytes/hash matched before/after. CDC did not perform an actual publish or relabel that primary command as an independent rerun. No upload, remote Git write, GitHub release or main merge occurred. Copied primary logs/probe have trailing whitespace normalized only; results/semantics unchanged. The portable package identity probe is retained under artifacts/reproducers.

## Notes and tag

Reviewed audience-ready staged notes against accepted APIs/timing/import/state/compatibility. “Since 0.1.0” remote publication-history check is primary-attributed in the adjacent note review; CDC did not repeat remote requests. Notes accurately distinguish conservative editable import, structural inspection and intentionally changed scalar/duration behavior. Installation examples describe intended post-publication use, not an already published 0.3.0.

CDC sent pre-tag acceptance only AFTER independent final package gates passed; tag 0.3.0 was absent on the pre-tag check. Primary then created the authorized LOCAL annotated tag. CDC inspected actual type/object/message: type tag, object **dddcfecd8fab9d5c7885a4333691a66a913c9d8f**, peels to exact e1afc622272288bf680aae7fc568aa8f6c9caa5c; message “Fermata 0.3.0” with the actual timing/import/metadata/REPL changes. No force/replace/push. R001–R006 accepted as LOCAL technical readiness. Publication and explicit Operator project acceptance remain held/pending respectively.
