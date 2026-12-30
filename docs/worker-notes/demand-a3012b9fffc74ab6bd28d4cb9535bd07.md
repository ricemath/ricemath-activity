Plan: go module already ricemath.com/activity; add authors and maintainers to ada/alire.toml; add a Go test in go/ that reads ada/alire.toml; run go test on it; add CHANGELOG.d line.
Added authors/maintainers to alire.toml and go/ada_metadata_test.go. maintainers-logins not present (left unchanged, empty). Next: run go test, add CHANGELOG.d line.
Done: committing. Focused test: go test -run TestAdaPackageFields passes.
Last: committed 16694ec1 with changelog; focused Go test passes. Stopping.
