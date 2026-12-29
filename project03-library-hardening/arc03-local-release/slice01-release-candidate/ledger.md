# Release candidate ledger

Actual final dispositions identify source e1afc62 and its independently checked artifact.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| R001 | Workspace, lock, binary and package metadata agree on 0.3.0 | Actual diff, cargo metadata offline/locked and --version | serious | Operator release request | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
| R002 | Exact release candidate passes required local gates | Native test/lint/95%/strict docs; default/render and installed MSRVs, inherited proof only for unchanged inputs | serious | AGENTS/Arc02 | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
| R003 | Real local crate builds and contains correct source/readme/licenses | cargo package locked/offline, actual unpacked archive, local compile/smoke and publish --dry-run | serious | OPS-05/release | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
| R004 | Release notes describe actual changes and compatibility accurately | Compare claims to accepted roots, APIs/import behavior/MSRV and artifact | serious | Draft notes | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
| R005 | Local annotated 0.3.0 tag identifies accepted source only after all green | Check tag absent before action; inspect tag object,target,message and clean source | serious | Explicit local-tag authority | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
| R006 | Independent review, remaining limits and retrospective complete | Actual CDC review/close and arc/project bubble-up | serious | Autonomous | done | [CDC verification](cdc-verification.md) · reproduced | Exact e1afc62 local readiness; publication held |
