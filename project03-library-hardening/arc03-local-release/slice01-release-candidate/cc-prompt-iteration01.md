# Release scope clarification — 2026.12.28

This numbered sibling preserves the issued initial packet. Primary oversight clarified two authorized local-release details before release edits. This is a scope correction, not a source defect or spent repair refinement. All initial requirements remain unless explicitly superseded below.

1. The existing local tag convention is 0.1.0 without a prefix. The new LOCAL annotated tag is **0.3.0**, not v0.3.0. Check the name is absent, wait for independent acceptance of every pre-tag release gate, then primary may tag the exact accepted source. No replacement, push or remote release.
2. The authorized local checks include **cargo publish --dry-run --locked -p fermata**. This supersedes the initial packet's exclusion of publish dry-run. The command must retain --dry-run; an actual cargo publish without that flag remains forbidden. Inspect its actual validation result and preserve output with secrets absent. Use available offline cache where supported; no upload, registry mutation or real Make publication target. Local package verification/tests/all-feature checks remain required.

Current notes draft also includes the primary's “Since 0.1.0” baseline correction, attributed in its adjacent review record. Report actual source/gates/artifact and dry-run exit; none is preaccepted. The original execution dependency on Arc02 acceptance and explicit publication hold remain binding. No additional Operator permission or preflight is needed for these clarified local checks.
