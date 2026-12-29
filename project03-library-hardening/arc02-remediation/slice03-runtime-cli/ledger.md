# Slice acceptance ledger

Actual current dispositions follow; source-author checks remain distinct from independent review.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| R001 | Editable import with structural compatibility and no partial/lossy success | Actual CLI supported/unsupported/file/stdin round trips | serious | RUN-01 | done | [Final CDC review](cdc-verification.md) · reproduced | Final supported import/structural/file boundary at 7a8097c |
| R002 | Recoverable sessions and successful state/history updates | Candidate/public/private real-entrypoint tests including absent manager | serious | RUN-02–04 | done | [1b9b37f review](cdc-verification.md) · reproduced | |
| R003 | History/time/input/render boundaries safe and compatible | Malformed/boundary/mixed-filter/Unicode/comment/direct accessor regressions | serious | RUN-05–09 | done | [1b9b37f review](cdc-verification.md) · reproduced | |
| R004 | Stdout/error/docs behavior correct | Closed/open stdout,failed file and strict docs controls | serious | RUN-10/OPS-05 subset | done | [1b9b37f review](cdc-verification.md) · reproduced | |
| R005 | Independent exact candidate review and closure | CDC diff/gate witness,all roots accounted,retrospective | serious | Autonomous | done | [Final CDC review](cdc-verification.md) · reproduced | Exact integrated review and closure complete |
