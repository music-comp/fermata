# Tooling retrospective — 2026.12.28

CDC inspected initial/corrective prompts, actual81b2ff0/b277224 diffs, inert gates, package bytes and minimum-toolchain checks. Result: accepted scoped fixes after one refinement; integrated source coverage remains pending.

A broad 28-case script passed while curl|bash still masked failed prerequisites. Independent inspection and one missing-tool/download-failure control found that existing OPS-03 gap. Correction used a checked owned temporary script; eight follow-up controls checked installer failure, fast path and cleanup as well as download status. This supports retaining caller-boundary negative controls; it does not show that more cases alone universally improve quality. Original failures/partial success stayed visible.

Recommend future integration review trace each prerequisite through its downstream effect and inspect actual package bytes; owner CDC/primary integration. Native gates should expose real A/B warnings, never be softened to make this tooling slice green. Recommendation adopted in Slice05 contract, effect on final integration not yet observed. No framework change or new trial proposed.
