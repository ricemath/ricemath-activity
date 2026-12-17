#!/usr/bin/env bash
# Network preparation for CI; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOFLAGS='-p=2'
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 qemu-user gcc-aarch64-linux-gnu libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl octave perl perltidy python3-dev python3-pip python3-venv wine wine64 r-base-core r-cran-testthat gfortran
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0 fpm==0.14.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

# The gate resolves the Excel lint tools and type declarations from this prefix.
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$js_tools" --no-audit --no-fund \
  eslint@9.39.1 prettier@3.6.2 typescript@5.9.3 typescript-eslint@8.46.2 @types/node@22.15.30
# Fetch each independent dependency graph, including packages outside the workspace.
git ls-files -z -- Cargo.lock '*/Cargo.lock' | while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done
