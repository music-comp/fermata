---
project: project03-library-hardening
status: closed
depends-on: []
blocks: []
related: [project01-fermata-language, project02-interactive-framework]
---

# Library hardening

Deliver an evidence-led full-library diagnosis, a finding-driven remediation plan and fixes, then a locally validated 0.3.0 release candidate. The Operator authorized Autonomous Mode across this project, with final oversight retained by the primary assistant. The original authorization stopped at local release readiness. The Operator accepted that handoff and authorized the [release sequence](closing-report.md#operator-acceptance) on 2026.12.28. No planning merge into main. Historical Project01/02 acceptance remains open; this project makes only the claims it proves.

## Compact preflight — 2026.12.28

- Source: `/Users/oubiwann/lab/music-comp/fermata`, dedicated branch `project03-hardening`, baseline `a428412`; initial index and worktree clean. Rust population measured as 104,287 tracked lines. Revalidate branch/revision/dirty inputs on every handoff.
- Planning: orphan `planning`, `/Users/oubiwann/lab/music-comp/fermata/.worktrees/planning`, initial HEAD `2377efe`; initially clean. CDC is sole planning/index writer. Oversight owns source mutations and executable checks; CC audit contexts read source and write only their assigned `/private/tmp` return files.
- Roles selected by Operator, relayed by oversight: CDC = OpenAI Sol 6.1 High; CC = OpenAI Luna 6 High; primary assistant = final oversight. These are requested role settings, not independently verified backend identities. Two CC contexts are justified by separable audit populations in a 104k-line library. No CRC is appointed. CDC independently reviews CC evidence; oversight independently checks assembled composition and CDC-authored work. Review records identify actual contexts.
- `make help` inspected; build targets clean `bin`, so output ownership must precede build/cleanup. Render sibling `../verovioxide/crates/verovioxide` exists. Current manifest uses optional registry verovioxide 0.3; distinguish current resolution from historical sibling instructions.
- Local source edits/commits are authorized only after diagnosis and remediation planning. During Arc01 source stays unchanged. No remote or pipeline triggering actions are authorized. Default executor fails before launch because the configured Codex writable root includes a symlink; authorized local operations currently require escalation. Do not change host configuration.
- Governing local instructions: root `AGENTS.md`, planning `AGENTS.md`; collaboration-framework 3.3.0 (Autonomous Mode, project-management README/02/03 and prompt guide), code-auditing 2.0.0, rust-guidelines 2.0.0, testing 1.3.0, work-verification 2.8.0. Installed skill root: `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.

## Roadmap and dependencies

| Arc | Result and destination | Dependency / state |
|---|---|---|
| [Arc01 library audit](arc01-library-audit/arc-plan.md) | One bounded diagnosis at a428412, dated index/Rust report/synthesis under its slice; independent reconciliation of findings and coverage | Closed/accepted at a428412; source unchanged |
| [Arc02 finding-driven remediation](arc02-remediation/arc-plan.md) | Accepted diagnosis becomes a complete prioritized repair plan, then reviewed fixes/tests/docs in implementation checkout | Closed/accepted at 7a8097c after five scoped repair slices |
| [Arc03 local 0.3.0 preparation](arc03-local-release/arc-plan.md) | Version/package/documentation/feature checks and local release candidate; remaining risks and explicit publication hold | Accepted at e1afc62 with local tag 0.3.0 |

The first usable increment is the accepted audit and its actionable handoff. Audit recommendations do not authorize opportunistic repairs before the diagnosis gate. Broad repair authorization already exists; CDC must first settle a source-grounded remediation plan and preserve decisions requiring the Operator. Ambiguous public semantics, material architecture/scope changes and unavailable selected models pause affected work for oversight/Operator resolution.

## Acceptance and closure

See [project ledger](ledger.md). Required gates include source-native tests/lint/docs/package checks, zero unresolved warnings and the 95% library coverage floor; `make coverage` without default features does not establish render coverage. Local release readiness is distinct from publication. CDC self-checks remain attested; substantive fixes need independent acceptance. Use `cdc-verification.md` with actual reviewer attribution at slice scale; oversight records arc/project composition independently. Close and bubble up every scale; CDC retrospectives remain mandatory. Preserve issued prompts, findings, failed observations and five-iteration limits.

## Version history

2026.12.28 · v1.0 · Opened authorized project; diagnosis precedes repair planning and local release preparation. No historical acceptance was upgraded.

2026.12.28 · v1.1 · Arc01/Slice01 accepted 42-root diagnosis; Arc02 detailed next with five scoped repair slices, A-owned checked timing foundation, editable-import candidate/structural compatibility and strict docs failures. Earlier initial preflight remains historical; A/B worktrees now project03-a/project03-b at a428412, with separate local targets.

2026.12.28 · v1.2 · Scoped A/B reviews complete with explicit Slice05 printer reentry; exact integrated 7a8097c under independent composition. Arc03 local 0.3.0 packet opened prospectively at primary request. Local annotated tag allowed only after final independent green; no external write or publication authority added.

2026.12.28 · v1.3 · All audit/repair/local release technical criteria independently complete. Exact e1afc62 crate and local annotated 0.3.0 verified. P006 awaits explicit Operator acceptance only; no external publication/write.

2026.12.28 · v1.4 · Operator accepted the independently verified handoff. P006 closes Project03. The subsequent release uses the existing 0.3.0 tag only after successful CI on the matching main commit.

2026.12.28 · v1.4 · Authorized post-acceptance correction/release continuation complete at published b696b59. All five actual main CI jobs green; 95.41% current-meter lines; remote annotated tag, exact GH notes and registry artifact checksum independently reconciled. Original project acceptance retained; [actual endpoint](arc03-local-release/slice01-release-candidate/post-acceptance-release.md).
