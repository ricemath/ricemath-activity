# Worker notes: ACTIVITY-PACKAGES-CARRY-LICENCE-TEXTS (revision 4)

- Plan: fix the failing Go licence test (go/NOTICE differs from root NOTICE), add tools/third_party_notices.py, regenerate NOTICE, add gate step --check, correct libm licence line, copy NOTICE/licence files for wheel and npm where they exist.
- Constraints: no cd chains, no rm, Write/Edit for files, focused tests only (no full gate run).
