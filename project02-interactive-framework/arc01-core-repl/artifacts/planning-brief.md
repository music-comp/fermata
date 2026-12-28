# Phase 6a

We're continuing development on Fermata, an S-expression DSL for music notation (Rust, compiles to MusicXML). Phases 1–5 are complete (IR types, MusicXML emit/parse, S-expr read/print, user-facing syntax compiler). We're now planning Phase 6: the interactive REPL and collaborative infrastructure.

I'm attaching the key planning documents from our most recent design session.

- `crates/design/dev/0027-phase-6-interactive-framework-bootstrap-doc.md` is the bootstrap (project context, what exists, what we're building)
- `crates/design/dev/0028-phase-6-repl-collab-infra-overview.md` is the Phase 6 overview (crate layout, all 11 milestones, command reference)
- `crates/design/dev/0029-interactive-framework-project-map-phases-6-to-8.md` is the project map (detailed LOE, dependency graph, technical considerations per milestone)
- `./crates/design/docs/06-final/0006-fermata-crate-architecture.md` is the crate architecture (workspace structure, split rationale, Cargo features)
- `./crates/design/docs/05-active/0005-repl-session-management-and-collaborative-architecture.md` is the design proposal and has a fairly full overview of the phase 6, 7, and 8 work we have planned, if you need deeper context on any specific subsystem.

I'd like to start planning the detailed milestone documents for sub-phase 6a (milestones 6a-1, 6a-2, 6a-3) — following the same pattern as our Phase 5 milestones (0022–0026). Each milestone doc should be a self-contained planning document for Claude Code implementation: tasks, code sketches, test criteria, acceptance conditions. I've included 0022 for reference as a template:

- `crates/design/dev/0022-phase-5-fermata-syntax-milestone-1-foundation.md`
