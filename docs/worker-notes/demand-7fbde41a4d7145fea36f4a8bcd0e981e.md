# worker notes demand-7fbde41a4d7145fea36f4a8bcd0e981e
- Plan: extend scratch_or_build in tools/gate.sh to flag fortran/**/*.mod and *.smod (not go/go.mod).
- Remove the 2 tracked .mod files from git, add /fortran/**/*.mod to .gitignore.
- Check who reads the .mod files; the build step must regenerate them.
- 03:32 gate.sh scratch_or_build case added and tested; 2 .mod removed; .gitignore updated. Next: CHANGELOG, run scratch check on tree, commit.
- 03:32 last: scratch case verified on sample paths and on tracked list (no flags); committing. Fortran fpm gate step not run (needs target/release lib; whole gate not run per session rules).
