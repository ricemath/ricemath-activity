#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Fetch each independent dependency graph, including packages outside the workspace.
git ls-files -z -- Cargo.lock '*/Cargo.lock' | while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
