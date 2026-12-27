# Worker notes: ACTIVITY-PACKAGES-CARRY-LICENCE-TEXTS (attempt fixing post-check finding)

- Plan: the only finding is an untracked scratch file `.git-msg` in the repository root (lint: new-root-file).
- Move it into docs/ (new file in a folder), then remove the root copy.
- Earlier commit 416c3292 already makes go/NOTICE equal the root NOTICE; verify with the Go licence test only.
- Not running the whole gate (session limit); focused checks only.
- Moved the scratch message to docs/worker-notes/go-notice-commit-message.txt.
- Deleting root .git-msg was refused by the permission prompt; not retried. The root file remains and the new-root-file finding is still open until the owner or launcher removes it.
- Verified: root NOTICE and go/NOTICE are byte-identical (cmp).
- Last line: finishing now; about 5 minutes left is not a concern.
