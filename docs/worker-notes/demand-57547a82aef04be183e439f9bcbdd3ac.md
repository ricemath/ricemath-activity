# Worker notes: demand-57547a82aef04be183e439f9bcbdd3ac

- Plan: fix the lint finding first (untracked root file .git-msg). Move the scratch commit message into docs/worker-notes/, delete the root file, update the gate exclusion in tools/gate.sh.
- Second fix: the review finding says go/NOTICE differs from root NOTICE. Copy the root NOTICE over go/NOTICE, then run the Go licence test only.
- Not done in this session: the full task (third_party_notices.py, wheel licence copies, npm/C checks). Time and turn limits; reported as partial in the final message.
- 2026-12-27T05:43:22Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-57547a82aef04be183e439f9bcbdd3ac.md, go/NOTICE, python/pyrmathactivity/_errors.py, tools/gate.sh.
