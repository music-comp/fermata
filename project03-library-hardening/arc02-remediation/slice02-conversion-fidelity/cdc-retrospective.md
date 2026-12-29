# CDC retrospective — 2026.12.28

What worked: exact public witnesses and immutable commit deltas kept review bounded to the original fidelity contract. Primary grammar references plus independently authored IR values exposed symmetric parser/emitter bugs that self-roundtrips missed.

Improve: use a fresh target per archive from the start; a CDC-owned cache shared across snapshots is insufficient isolation. Preserve failed observations and distinguish a suspected cache cause from demonstrated source correctness. Carry explicitly deferred metadata to its owning composition row instead of presenting scoped integration readiness as full root completion.

Next: primary owns integration; CDC independently verifies the actual final candidate and final gates. No additional broad audit or recursive field inventory is required by this close.
