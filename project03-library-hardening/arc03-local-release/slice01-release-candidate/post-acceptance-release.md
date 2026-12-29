# Post-acceptance release continuation — 2026.12.28

Status active. Project03 was explicitly accepted and closed at planning 7077db4 after the e1afc62 local preparation. Main fast-forward and separate main/planning pushes then occurred under Duncan's explicit authority. The initial actual CI failure now blocks publication; it does not erase the historical diagnosis/local measurement/acceptance. This focused continuation uses [cc-prompt-iteration02.md](cc-prompt-iteration02.md), preserving issued earlier packets and completed ledger rows.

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
| F002 | Meaningful scoped A/B/primary tests and newer lint changes preserve accepted behavior | Named commits, actual oracles/diffs, CDC affected checks and integrated suite | open | Await actual candidates |
| F003 | Dependency/CI correction handles transient failure and propagates terminal failure; 95% scope stays intact | Primary source; CDC inert controls/config review | open | Await actual correction |
| F004 | Exact integrated correction passes new-meter floor, required local/package gates and actual CI | Primary integration/push; CDC independent code/local/artifact review and actual CI reconciliation | open | No local result substitutes for CI green |
| F005 | Local tag moves only after verified green; authorized remote release is actually completed and reconciled | Primary all writes; CDC read-only target/artifact/URL review | open | Publication not yet performed |

No gate closes merely from implementer proposed-done or artifact presence. Keep exact source/tool versions and denominator/counts. A substantive production correction needs another context's actual source/witness review. Append concise original/current outcomes here and link necessary evidence under artifacts; no mechanical missing-line inventory inline. Completed project acceptance remains recorded at its original source; final corrected-release identity reenters here.
