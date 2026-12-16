Plan: remove 12 govet shadow sites by assigning to the outer err/e (`if err = f(); err != nil`) in six go files.
Baseline.txt holds no go/ entries (grep found none), so nothing to lower.
Done: edits made, gofmt/vet/test run. No behaviour change.
