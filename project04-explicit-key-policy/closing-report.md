# Project04 local readiness

2026.12.30, CDC assembly at source `fe073a513738ad5d8650089828e1284a6bec4c88`. Technical implementation and distribution checks are complete. At the original technical-close cutoff, P005 awaited Operator acceptance and no merge, push or publication had occurred. Duncan's subsequent acceptance and separate release authorization are recorded below. No publication result was claimed at that acceptance-recording cutoff; the later release receipt follows separately.

## Project row walk

| Row | Disposition and evidence |
|---|---|
| P001 | Done, reproduced. CDC independently compiled/tested the actual final archive and extracted crate. Both public APIs/targets preserve explicit author intent, other defaults, later/per-part state and old callers. [Slice verification](slice01-policy-and-release/cdc-verification.md). |
| P002 | Done, reproduced. Actual independently built CLI tests exercise compile/import/recompile, option omission/default compatibility, clear structural conflicts, diagnostic parity and unchanged exact fidelity rejection. Oversight expanded installed-binary controls and verbatim audience examples pass. |
| P003 | Done, reproduced/reconciled. Full source/feature/MSRV/coverage/docs gates and local package/dry run pass. CDC independently reconciled actual crate identity/content and ran its complete default suite in a separate target. Current-meter no-default lines 95.41% exceed95%; no render-coverage claim. |
| P004 | Done. Primary oversight independently reviewed the actual CDC-authored project/slice close, verification and retrospective records against original logs and scope, including deviations. All nine child rows and both retrospectives complete. |
| P005 | Done. Duncan explicitly accepted Project04 at exact fe073a5 on 2026.12.30, relayed by primary oversight after the final handoff. This is the actual Operator decision, separate from technical readiness and the local tag. |

There is one child, [Slice01](slice01-policy-and-release/closing-report.md), accepted by CDC after actual source/archive/crate review and corrective read-only intake review. No arc wrapper was created. [Project verification](cdc-verification.md) checks the composed capability, and [project retrospective](cdc-retrospective.md) synthesizes the process observations. The latter does not replace the independent gate.

## Composed usable result

The package delivers the advertised opt-in through library root, source-to-IR and real CLI compilation/editable import. Existing entrypoints and literals keep their defaults; structural import remains independent. Source tests, extracted-package tests, isolated installed CLI and audience commands exercise the same final source. Oversight's temporary mdbook consumer adds the original downstream XML/MIDI witness without mutating the sibling or claiming its adoption/release.

The exact 0.3.1 crate has 99 files/478,834 bytes and SHA256 `f5dcc0c290877543c29e87c7c4f5813996eceee11caf8c86b2a69b6897484bbd`. It is retained as ignored `target/package/fermata-0.3.1.crate`, also in `/private/tmp/fermata-p04.M5JWC05B/release-target/package/`. Package VCS metadata identifies exact fe073a5; all 91 packaged Rust files and README/original manifest match CDC's pinned archive. No source/package mismatch remains. [Release notes](slice01-policy-and-release/artifacts/release-notes.md) are ready as audience copy.

Actual counts and gate limitations are retained in the slice close/verification rather than duplicated as competing totals. Important observations remain identifiable: initial CC fixture failure, CC pre-edit reading gap and post-hoc review, oversight scratch oracle correction and external Verovio warning. No production repair or scope expansion resulted. No deferred technical requirement is hidden. P004 is independently accepted. P005 is now closed by the subsequent explicit Operator decision below.

## Scope accounting and endpoint

The original API/CLI/import/documentation/test/release-preparation scope was delivered, with no substantive design change and no silent drop. Plan v1.1 only corrected slice-versus-project closing ownership. Project03 was not reopened; no other repository changed. Its endpoint was local release readiness. Further publication, remote writes or merging required separate authority, subsequently provided below.

## Local tag and final oversight

Primary oversight created local annotated tag `0.3.1`, object `29ce942f77061969bf1780a7565af8be6a81f395`, peeling to exact fe073a513738ad5d8650089828e1284a6bec4c88. CDC independently inspected the actual annotation and peel, clean source and unchanged main b696b59df7112ca6c8b5fd49e7ab62f156a69ce1. Primary oversight then reviewed this actual assembled close set and accepted P004. At that cutoff technical local readiness was complete, P005 awaited Duncan and no publication or remote write had occurred.

## Operator acceptance and separate release authorization

2026.12.30 · Duncan explicitly accepted Project04 at exact `fe073a513738ad5d8650089828e1284a6bec4c88`, relayed by primary oversight to CDC. P001–P005 are done and Project04 is closed.

He then separately authorized oversight to fast-forward main to the accepted candidate and push main and planning. After green main CI, oversight may push existing tag `0.3.1`, create the GitHub release with the prepared audience notes and publish crates.io. The green-main-CI gate remains binding. This entry records authorization only. No push, merge or publication receipt has been supplied at this recording cutoff. Oversight owns execution and will supply the final release receipt; CDC has only recorded acceptance on planning.

## Post-acceptance release receipt

2026.12.30 · Oversight executed the separately authorized release. CDC independently checked the live remote refs, GitHub APIs/job log and crates.io metadata/public download using read-only operations.

- Remote main is accepted [fe073a5](https://github.com/music-comp/fermata/commit/fe073a513738ad5d8650089828e1284a6bec4c88). Remote planning was acceptance commit [0f19591](https://github.com/music-comp/fermata/commit/0f195919d4a8fdc7fd33991d72c490058063d8c8) at this check, before this receipt. Remote annotated `0.3.1` object `29ce942f77061969bf1780a7565af8be6a81f395` peels to exact fe073a5.
- [Main CI 52824138846](https://github.com/music-comp/fermata/actions/runs/52824138846) completed successfully with all five jobs green before publication. Its actual coverage log reports Rust 1.101.0, cargo-llvm-cov 0.9.4, 4,101 passing library tests and 95.41% no-default library line coverage. Render coverage is not inferred.
- The regular, published [GitHub 0.3.1 release](https://github.com/music-comp/fermata/releases/tag/0.3.1) body equals the prepared [audience notes](slice01-policy-and-release/artifacts/release-notes.md) byte-for-byte, including the final newline.
- [crates.io 0.3.1](https://crates.io/crates/fermata/0.3.1) is published and unyanked. The [version API](https://crates.io/api/v1/crates/fermata/0.3.1) checksum is `f5dcc0c290877543c29e87c7c4f5813996eceee11caf8c86b2a69b6897484bbd`. CDC independently downloaded the public 478,834-byte crate and confirmed exact byte equality with the reviewed local artifact and exact fe073a5 VCS metadata. Oversight additionally reports the README KeyPolicy example passed from a fresh registry-only client pinned to `=0.3.1`.

[Tag CI 52825479800](https://github.com/music-comp/fermata/actions/runs/52825479800) is a distinct post-publication check. CDC and oversight independently confirmed completion with all five jobs successful at exact fe073a5. Oversight notified CDC of that result before this receipt was committed. Main CI above supplied the authorized pre-publication gate. Release verification is complete; publication does not reopen the accepted implementation or Project03.
