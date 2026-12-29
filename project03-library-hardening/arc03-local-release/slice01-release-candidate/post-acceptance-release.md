# Post-acceptance release continuation — 2026.12.28

Status closed: published 0.3.0 at b696b59, 2026.12.28 local date (public timestamps below are UTC). Project03 was explicitly accepted and closed at planning 7077db4 after the e1afc62 local preparation. Main fast-forward and separate main/planning pushes then occurred under Duncan's explicit authority. The initial actual CI failure now blocks publication; it does not erase the historical diagnosis/local measurement/acceptance. This focused continuation uses [cc-prompt-iteration03.md](cc-prompt-iteration03.md) after initial [iteration02](cc-prompt-iteration02.md), preserving issued earlier packets and completed ledger rows.

## Authority and boundary

Duncan authorized focused fixes while retaining 95%, correction push, and moving the LOCAL unpublished 0.3.0 annotated tag to the verified green commit, then the previously approved tag/GitHub/crates.io release sequence. Primary owns source integration and every remote action. CDC owns planning and independent read-only source/artifact review, without a source index or remote write. A/B retain their existing scoped assignments/worktrees at e1afc62. No new project or audit population is opened.

## Initial evidence and chronology

- Actual [CI run 52425531330](https://github.com/music-comp/fermata/actions/runs/52425531330) follows the first main push at e1afc62. Primary reports Rust 1.101.0, cargo-llvm-cov 0.9.4, 4,079 passing tests but 94.40% library lines; debug dependency installation hit HTTP 503. The retained watch excerpt independently shows coverage and debug dependency-check failures, but is not the detailed job log proving the reported toolchain/503.
- Available local comparison toolchain independently verified: cargo/rustc 1.100.1, custom cargo-llvm-cov 0.9.4 at /private/tmp/fermata-p03.JviAKS/ci-recheck/tools/bin. This differs from CI 1.101.0; actual corrected CI success must be observed separately. No CDC tool install.
- Primary's local baseline94 output reports 60,904 lines, 3,409 missed, 94.40%, 4,079 tests. CDC independently reproduced this on immutable e1afc62 with a fresh target; make coverage exited 2 (inner coverage 1), exactly 4,079 tests / 60,904 lines / 3,409 missed / 94.40%. See artifacts/post-acceptance-cdc-baseline.txt.
- Earlier accepted local 1.95-era report was 71,119 lines, 3,206 missed, 95.49%; preserve that original meter/population. A changed instrumented population is not by itself evidence of a source behavior regression. The required 95% floor remains unchanged.
- Historical local tag dddcfecd points to e1afc62 and its original crate hash remains historical. No corrected tag movement or publication is claimed here.

## Current follow-up gates

| ID | Required outcome | Owner / independent check | Status | Actual evidence |
|---|---|---|---|---|
| F001 | Initial CI/meter failure and exact current local comparison are recorded | Primary job evidence; CDC installed-tool/fresh baseline check | done | [CDC baseline](artifacts/post-acceptance-cdc-baseline.txt) independently reproduces 94.40%; actual CI detailed tool/503 report remains primary-attributed |
| F002 | Meaningful scoped A/B/primary tests and newer lint changes preserve accepted behavior | Named commits, actual oracles/diffs, CDC affected checks and integrated suite | done | Final b696b59 independent native/typed field/error/position checks; scoped reviews below |
| F003 | Dependency/CI correction handles transient failure and propagates terminal failure; 95% scope stays intact | Primary source; CDC inert controls/config review | done | 4b722b3 actual retry/error/cleanup review; 528 IR + 32 inert gates + 8 installer controls independently passed |
| F004 | Exact integrated correction passes new-meter floor, required local/package gates and actual CI | Primary integration/push; CDC independent code/local/artifact review and actual CI reconciliation | done | [Actual full green CI](artifacts/post-acceptance-actual-ci-green.json), exact b696b59, all five jobs success before tag movement |
| F005 | Local tag moves only after verified green; authorized remote release is actually completed and reconciled | Primary all writes; CDC read-only target/artifact/URL review | done | [Remote tag/GH release](artifacts/post-acceptance-published-github.json) and [registry checksum](artifacts/post-acceptance-published-registry.json) independently match reviewed b696b59 artifact |

No gate closes merely from implementer proposed-done or artifact presence. Keep exact source/tool versions and denominator/counts. A substantive production correction needs another context's actual source/witness review. Append concise original/current outcomes here and link necessary evidence under artifacts; no mechanical missing-line inventory inline. Completed project acceptance remains recorded at its original source; final corrected-release identity reenters here.


## Scoped independent reviews and precise contract reentry

CDC actual immutable diff reviews: A 5ac5cd3 adds explicit pitch/base/metadata/tempo expectations and invalid boundaries; its dynamic compile assertion initially checked only cardinality. Narrow requested refinement 05d01c6 independently asserts actual DynamicElement identities, including niente/n/Niente. Fresh Rust 1.100.1 run at 05d01c6 passed 28 language fidelity tests. B 7114329 adds seven nondefault emitter oracles for attributes, layout/playback/display, ornament/tuplet fields; fresh independent seven-test run passed. These are meaningful supplied-value assertions, not unasserted coverage execution or source behavior changes. Named integration mirrors preserve source; no metric scope/threshold exclusion was introduced.

CI 4b722b3 retries curl at most three times with two-second delay while retaining terminal download error propagation and temporary-script cleanup. The Clone helper is cfg(test), genuinely calls generic Clone and preserves equality/Copy checks; redundant homepage metadata is removed without changing registry dependency policy. Independent fresh 528 IR tests, 32 inert release/build gates and eight installer failure/success/fast-path/cleanup controls passed. No actual installer/network publication was used for these controls. Applicable AP-09, ID-13, EH-01/EH-04 and unchanged warning/floor policies retained.

Separate bounded observation: the actual initial B code still silently omitted supplied credit Link/Bookmark and custom appearances; bare compact lyric was skipped while expanded empty created one blank syllable, and a compact populated verse also lost its metadata. [Portable typed witness](artifacts/reproducers/post-acceptance-emitter-edges.rs) independently returned three preserved=false results and zero populated verse at B7114329. Its final intentional assertion failure is a RED harness result, not a library panic. This directly reenters the existing B §2/§6 known-populated preserve-or-error promise. Primary agreed; b696b59 now explicitly rejects unsupported credits with contextual read/write errors, writes ordered/escaped custom appearances and retains compact lyric fields via the existing helper. No general conformance expansion. Original acceptance is preserved; this additional concrete omission and its correction are recorded honestly here.

CDC inspected actual b696b59 production delta and independent supplied-field regressions, including otherwise valid part-list fixtures, compact/paired/prefixed credit errors with byte positions, typed InvalidData variants, escaped ordered appearance values and populated lyric metadata. Primary supplement 9993feb additionally asserts notation order/attributes, alternative forms, typed note metadata and ornament accidental attachments. Final native full suite independently executes those oracles. [Same typed witness GREEN](artifacts/post-acceptance-cdc-edge-green.txt): credit link/bookmark explicit errors, custom appearance retained, bare/expanded/populated lyric count one and verse retained. [Original RED](artifacts/post-acceptance-cdc-edge-red.txt) preserved.

## Current local correction verdict — b696b59

**Independently accepted for local correction readiness.** Fresh immutable /private/tmp/fermata-cdc-ci-final.1qy6b2uf; installed Rust 1.100.1, selected cargo-llvm-cov 0.9.4, offline cached dependencies and new separate native/coverage targets. Native make test: 4,100 all-feature library + 9 import + 3 output + 6 conversion + 62 doctests passed, 16 ignored. Native all-target make lint, strict warnings-denied all-feature docs, all-feature build and 14-topic/public CLI smoke passed. Independent make coverage: 4,101 no-default tests, **61,546 lines / 2,824 missed / 95.41%**, exit0 with unchanged enforced 95% floor. Exact [gate receipts](artifacts/post-acceptance-cdc-final-gates.json) and [summary](artifacts/post-acceptance-cdc-final-summary.txt).

Actual rebuilt 0.3.0 crate independently inspected: 98 files, 475,336 bytes; SHA-256 **140ced4ea8d90014aa10a2833702dc85b8adf0ffcfdc04549ef2e1398174b32f**, clean VCS b696b59. Every Rust source/test, original manifest, README and license byte matches immutable source. [Artifact receipt](artifacts/post-acceptance-cdc-final-artifact.json). Primary's actual package/dry-run/unpacked/MSRV/native logs are retained separately; they are not relabelled as CDC execution. Primary's older 1.95 meter additionally reports 96.36% of 72,240 lines with 2,631 missed; this differs from the new meter and is explicitly separate. Copied log trailing whitespace normalized only.

Final notes [release-notes-final.md](artifacts/release-notes-final.md) copy the approved draft with ONLY the two requested sentences about custom appearance/verse preservation and explicit unsupported credit errors. Original draft unchanged.

Actual corrected CI [52427499189](https://github.com/music-comp/fermata/actions/runs/52427499189) is at exact b696b59. CDC read the actual coverage job log: Rust 1.101.0/llvm-cov 0.9.4, same 4,101 / 61,546 / 2,824 / 95.41%; [excerpt](artifacts/post-acceptance-actual-ci-coverage.txt). CDC also queried GitHub read-only: coverage and Rust 1.85 successful, remaining debug/release/Rust 1.87 jobs still in progress at that observation. Local readiness is NOT full CI/release completion. F004/F005 remain open until actual green/tag/publication outcomes. Primary owns all writes; no CDC source/index/remote mutation.


## Final actual CI and publication close

CDC independently queried the official GitHub API through read-only gh after completion: actual main [run 52427499189](https://github.com/music-comp/fermata/actions/runs/52427499189) is completed/success at **b696b59df7112ca6c8b5fd49e7ab62f156a69ce1**, with all five debug/release/coverage/Rust 1.85/Rust 1.87 jobs completed/success. [Full-green receipt](artifacts/post-acceptance-actual-ci-green.json). CDC returned final pre-tag acceptance while the local tag still pointed to e1afc62; only then did primary perform the authorized local tag movement and publication. No CI threshold or source coverage scope was weakened.

Actual published endpoint independently checked READ-ONLY via official GitHub/crates.io APIs:

| Item | Verified result |
|---|---|
| Remote main and annotated tag 0.3.0 | Both identify b696b59; tag object **d1a39f94733b8ff5863150169d383953961f3942**, target type commit; local annotation/target agree |
| [GitHub release 0.3.0](https://github.com/music-comp/fermata/releases/tag/0.3.0) | Public, non-draft, non-prerelease; published **2026-12-29T01:55:32Z**; public notes match release-notes-final.md exactly after final newline normalization |
| [crates.io 0.3.0](https://crates.io/crates/fermata/0.3.0) | Published **2026-12-29T01:55:45.660628Z**, non-yanked, Rust 1.85, MIT OR Apache-2.0, 475,336 bytes |
| Registry checksum | **140ced4ea8d90014aa10a2833702dc85b8adf0ffcfdc04549ef2e1398174b32f**, exactly the independently inspected rebuilt crate |

Official [GitHub receipt](artifacts/post-acceptance-published-github.json), [registry receipt](artifacts/post-acceptance-published-registry.json) and [actual primary upload confirmation](artifacts/post-acceptance-primary-publish.txt) retained. Primary additionally downloaded static.crates.io's actual crate and compared every byte/VCS/checksum to the reviewed artifact; that download/cmp remains primary-attributed, while CDC independently verifies the official checksum equality. No CDC push/tag mutation/GitHub write/registry upload occurred. Main source is clean on independent local check. Planning remains an orphan branch and is never merged into source.

All F001–F005 are now done. Earlier e1afc62 acceptance, old local tag/artifact, initial CI failure and intermediate pending observations above are historical and preserved. This continuation completes the already authorized release, without inventing another Operator acceptance or resetting the closed project. Primary reported separate post-publication tag workflow [52428961955](https://github.com/music-comp/fermata/actions/runs/52428961955); it is distinct from the required preceding green main CI and is not represented here as the release prerequisite.

### Focused continuation retrospective

Capturing exact compiler/instrumenter and denominator mattered: the earlier local meter was not the current CI meter. Reproducing actual tooling, preserving the 95% floor and asserting supplied values resolved the failure. Earlier audit/review missed the populated credit/appearance no-op arms and compact verse edge; this was a review miss, not a newly introduced CI regression. Direct independent RED/GREEN witnesses corrected the concrete preserve-or-error promise before publication. Future release preparation should compare the current CI toolchain before tagging and retain exact artifact/registry identity through upload. No broad new audit or schema expansion was needed.
