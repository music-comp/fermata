---
project: project04-explicit-key-policy
status: closed
depends-on: []
blocks: [mdbook-fermata-explicit-key-adoption]
related: [project03-library-hardening, mdbook-fermata/project01-first-release]
---

# Explicit key policy and local 0.3.1 readiness

Deliver an additive compiler key policy and matching CLI compile/editable-import flags, then prepare a fully checked local 0.3.1 candidate. Existing compilation keeps its C-major default. The opt-in preserves undeclared tonality without disturbing explicit keys, other defaults or later changes. The design input is the sibling mdbook-fermata `project01-first-release/arc01-working-example/arc-plan.md`, **Proposed Fermata API**, read-only provenance at project opening. Its proposal is authorized here by Duncan's request: “Agreed! :-D Let's set up Project04 in Fermata and implement this, including the CLI flags. Same Autonomous Mode setup as Project03, with you overseeing CDC and CC. Prepare 0.3.1 for release and pause before publishing.”

## Operator acceptance and current release authority

2026.12.30 · Duncan explicitly accepted Project04 at `fe073a513738ad5d8650089828e1284a6bec4c88`, as relayed by primary oversight. P005 is done and the project is closed. He separately authorized oversight to fast-forward main to that accepted candidate, push main and planning, then after green main CI push the existing `0.3.1` tag, create the GitHub release using the prepared notes and publish to crates.io. This is authority for the subsequent release sequence, not evidence that any remote operation or publication has occurred. Oversight owns execution and the final release receipt. CDC's current assignment is planning-only acceptance recording.

The original local-only scope and publication pause below remain the historical pre-acceptance contract. The explicit release authorization above supersedes that pause for the named sequence only. Issued guidance and earlier evidence cutoffs remain unchanged.

## Original scope, roles and compact preflight

- Entire Project04 local execution is authorized, including ordinary iterations, commits, independent checks and technical closing/retrospectives. Endpoint: reviewable local 0.3.1 candidate; pause before publication. No remote write, merge, other-repository mutation or publication. Only oversight may make a local annotated tag after readiness. Operator acceptance remains explicit and separate from technical readiness. Project03 remains closed.
- Source `/Users/oubiwann/lab/music-comp/fermata`: dedicated `project04-explicit-key-policy`, baseline `b696b59`; clean index/worktree at initial inspection, branch created by oversight. Revalidate on handoff. Planning: existing orphan `planning` at `.worktrees/planning`, initial `7e0f56b`, clean; CDC is sole planning/index writer.
- Approved requested role settings relayed by oversight: CDC OpenAI Sol 6.1 High; CC OpenAI Luna 6 High; primary Sofie final oversight. Backend identity is unverified. Two-contributor arrangement, with independent oversight composition and review of oversight-authored release changes. No CRC, no further spawning.
- CC owns library/compiler/CLI/import implementation, tests and shipped README/docs. Oversight owns source `AGENTS.md`, version manifests/lock, packaging, external-plugin smoke and final full gates/MSRVs. Source writes and gates serialize at handoff; CDC never edits implementation. CC commits only named owned paths; oversight preserves the same discipline. Every assistant commit has both required trailers.
- Governing skills: collaboration-framework 3.3.0; project-management required planning/closing guides; engineering-methods 2.1.0 prompt contract; work-verification 2.8.0; rust-guidelines 2.0.0; testing 1.3.0. Installed root `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`. `make help` inspected. Build targets clean `bin`; inspect ownership first. Default sandbox fails before launch on configured symlinked Codex root; use reviewed escalation, not host configuration changes.

## One usable slice

[Slice01 policy and release](slice01-policy-and-release/slice-plan.md) delivers API, real CLI flows, documentation, meaningful compatibility tests and locally packaged 0.3.1. One coherent policy threads through an existing compiler into both consumers; this fits one implementation context with review headroom, so no arc wrapper. [Project ledger](ledger.md) retains composition/release claims separately from child acceptance.

## Acceptance

CDC independently checks actual CC commits and reproduces affected behavior using its own temporary target. Oversight runs full source gates, 95% no-default library line floor, feature/MSRV checks, strict docs, packaging and consumer smoke. CDC independently verifies actual final commit/archive and extracted crate with separate targets; outputs and package identity must match the reviewed candidate. Source success alone does not prove packaged API/CLI behavior. `make coverage` does not establish render coverage. All warnings and findings receive disposition; no self-acceptance. Slice and project have closing report, actual attributed independent verification, and CDC retrospective; no arc records are needed.

## Version history

2026.12.30 · v1.0 · Authorized single-slice project opened from published b696b59; additive key intent and local-release endpoint fixed; publication held.

2026.12.30 · v1.1 · Opening self-check corrected S009's scale attribution: slice review/retrospective close at S009, parent composition/project retrospective remain P004. Was: S009 also mentioned project retrospective. No obligation removed; this avoids a child/parent closing dependency cycle. Issued prompt preserved.

2026.12.30 · v1.2 · Slice01 accepted at fe073a513738ad5d8650089828e1284a6bec4c88 after independent archive/crate tests and all oversight gates. Technical composition and both retrospectives complete. Local annotated tag 0.3.1 verified. P005 alone awaits explicit Operator acceptance; publication remains held.

2026.12.30 · v1.3 · Duncan explicitly accepted exact fe073a5, closing P005 and Project04. Separately authorized the ordered main/planning push, green-main-CI gate, existing tag push, GitHub release and crates.io publication. Oversight executes; release receipts remain pending. Prior local-only cutoffs are historical.
