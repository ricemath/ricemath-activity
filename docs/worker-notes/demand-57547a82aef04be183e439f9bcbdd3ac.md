# Worker notes: ACTIVITY-PACKAGES-CARRY-LICENCE-TEXTS (revision 4)

- Plan: fix the failing Go licence test (go/NOTICE differs from root NOTICE), add tools/third_party_notices.py, regenerate NOTICE, add gate step --check, correct libm licence line, copy NOTICE/licence files for wheel and npm where they exist.
- Constraints: no cd chains, no rm, Write/Edit for files, focused tests only (no full gate run).
- Found: go/NOTICE and NOTICE already share one blob at HEAD; libm line says MIT; gate step, wheel copies, npm and C copies, pyproject license-files already present.
- Ran: third_party_notices.py --check (no output, passes); go test -run Licence (both PASS).
- Last: no source change needed; .git-msg is an untracked leftover that could not be removed without rm.
