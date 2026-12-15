#!/usr/bin/env bash
# Format the Perl files with the repository perltidy profile.
set -eu
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
for f in "$@"; do
  perltidy --profile=perl/.perltidyrc -st "$f" > /tmp/tidy.out
  cp /tmp/tidy.out "$f"
done
