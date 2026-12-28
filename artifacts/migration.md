# Fermata migration · Part I

The source cutoff is `e3691438c4f7ce6eb7723d8d1a821e924f24d58a` on main and github/main. codeberg/main and macpro/main pointed to fe33a12. The sole tag 0.1.0 pointed to bb02e61. The orphan planning worktree carries no release split. The initial index and ordinary working tree were clean. Nothing here activates an assignment.

## Reading order

1. [Language](../project01-fermata-language/project-plan.md) · five phases, 28 slices including two later interface plans.
2. [Interactive framework](../project02-interactive-framework/project-plan.md) · four 6a records, then roadmap only through Phase 8.
3. [Source dispositions](sources.tsv) · exhaustive removal and replacement list including ignored inputs. [Change chronology](changes.md) locates each diff. The [backlog](historical-backlog.md) spans both projects. Its checked refactor entry explicitly records a pivot. A check mark alone is an assertion.

Original design documents lead on intent, development records on task detail. Workbench copies supplement these only for distinct evidence. Git diffs establish changes. Test counts, reviews and coverage claims are historical and at most attested here. No independent functional verification, release decision or accepted closure follows. Dates in embedded originals are unchanged. Old paths, obsolete instructions and even contradictory headings inside originals remain quotations. Use the inventory for crosswalks.

## Design catalogue

The generated index is replaced by this crosswalk. D identifies design records, V identifies development records and R identifies other sources. The [catalogue cache](catalog-state.json) retains the eight original checksums and metadata, including suspect author fields. Active and Final are historical document states.

| Key | Design | State | Last updated |
|---|---|---|---|
| D0001 | [Fermata Lisp — Project Inception](../project01-fermata-language/artifacts/inception.md) | Final | 2026-02-02 |
| D0002 | [MusicXML → Fermata IR Analysis Workflow](../project01-fermata-language/arc01-music-ir/artifacts/schema-workflow.md) | Final | 2026-02-02 |
| D0003 | [MusicXML Schema Triage for Fermata](../project01-fermata-language/arc01-music-ir/slice01-schema-triage/artifacts/schema-triage.md) | Final | 2026-01-31 |
| D0004 | [Fermata IR S-Expression Format Reference](../project01-fermata-language/arc04-sexpr-read-print/artifacts/ir-format.md) | Final | 2026-02-01 |
| D0005 | [REPL, Session Management, and Collaborative Architecture](../project02-interactive-framework/artifacts/session-architecture.md) | Active | 2026-02-01 |
| D0006 | [Fermata Crate Architecture](../project02-interactive-framework/artifacts/crate-architecture.md) | Final | 2026-02-01 |
| D0007 | [Fermata CLI Redesign Plan](../project01-fermata-language/arc05-language-compiler/slice06-cli-redesign/slice-plan.md) | Final | 2026-02-02 |
| D0008 | [REPL Image Rendering Architecture](../project02-interactive-framework/arc01-core-repl/slice02-terminal-ux/artifacts/rendering.md) | Active | 2026-02-02 |

## Content comparisons

All 42 workbench Markdown comparisons used content and line differences. V0034 and workbench/0034.md are identical (407 lines). The jump-start brief and TODO are separate records.

- 21 exact copies share a destination, and six are complete bodies without the design header.
- Ten older files are byte-identical to earlier tracked revisions. Use the exact commit and path in the inventory. These include earlier chat prompts, the early language bootstrap, five draft compiler plans corrected by 5b73394 and both original pre-pivot 6a designs at 77699b3. No second copy or invented iteration is needed.
- Five variants have reversible differences against the named source. The changes preserve the [early IR notation](../project01-fermata-language/arc04-sexpr-read-print/artifacts/early-ir-format.diff), [old module spelling](../project02-interactive-framework/artifacts/bootstrap-module.diff), [proposal fences and diagram](../project02-interactive-framework/artifacts/proposal-markdown.diff), [parser title and spacing](../project01-fermata-language/arc03-musicxml-parser/slice02-notes-attributes/artifacts/parser-draft.diff) and [API spacing](../project01-fermata-language/arc05-language-compiler/slice07-library-api/artifacts/api-spacing.diff). Apply each to its original source bytes, before any migration headers.
- The [Word proposal](../project02-interactive-framework/artifacts/design-proposal.docx) is a distinct asset. Its package creation timestamp reads 2026-02-01T23:19:12.352Z. The title page marks version 0.1.0, February 2026, Draft. Its running header and page numbering survive. Pandoc plain-text extraction yielded 7,200 vs 7,193 lowercase word tokens for DOCX vs older Markdown. The differences are the relocated framework title and seven version/date/draft tokens. Pandoc warned on escaped In[n] math in Markdown, so this comparison says nothing about symbol or layout fidelity. Both formats are recoverable. The version is proposal metadata, independent of the Git tag.

## Dispositions and replay

The inventory uses repository-relative inputs and planning-relative destinations. Tracked dates are the last path commit’s author timestamp at cutoff. Ignored dates are approximate filesystem mtimes in UTC, never delivery or authorship evidence. For historical matches the commit column identifies the earlier blob. Original claims can be inspected via `git show COMMIT:PATH` and the SHA-256 column checks the entire original.

- Verbatim files retain every byte. Embedded and split records use ordered `path@offset+length` byte spans, zero-based. V0007 has its common sections at arc scale and five detailed milestone sections at slice scale. V0014 is preserved in the parser ledger. V0029 is embedded in the interactive plan.
- Exact and body matches reference a source ID, with the omitted byte count after @ for bodies. Variant entries name that ID and the patch. Historical, reindexed, replaced and retired entries use immutable Git references. The obsolete local cache ignore rule was the single line `*` with LF (hex 2a0a).
- The design crate was a private, dependency-free documentation stub with a comment-only library and no dependants. Its manifest and library, the isolated lock entry, workspace membership and the config targeting only the two retired design directories are redundant. The implementation guide replaces CLAUDE.md as AGENTS.md. The only other main edit is the root worktree ignore.
- The analysis directories supply ten outputs, ten reviews, their two expectation guides and the assembly report. These have no live build, source or README references. The nested MusicXML checkout, general coverage guidance, local Rust skill symlink, application source, product docs, CI, logos, examples, tools and local outputs stay in place.

Run `python3 artifacts/verify-migration.py` here with the original Git objects available. It reconstructs every listed input, checks the tracked population and validates the canonical tree. Passing that check measures migration fidelity only.
