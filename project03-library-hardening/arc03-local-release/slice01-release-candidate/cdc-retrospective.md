# CDC retrospective — 2026.12.28

Inspect the real crate, not just an archive-source rebuild: VCS identity, normalized manifest, source/tests, README and license bytes mattered. Moving unchanged unpacked source outside workspace ancestry makes consumer-style checks valid without manifest edits. Fresh per-artifact targets avoid the earlier cache isolation weakness.

Release-only version/docs changes justified explicit carry of unchanged behavioral/coverage/MSRV inputs while exact packaged tests, lint, docs and CLI were rerun independently. Preserve source-author dry-run results as actual separate evidence. Local tag convention and safe dry-run authority were clarified in a numbered sibling, not by rewriting an issued prompt.

Local readiness is complete. Pause before any publication; project acceptance remains the Operator's decision.
