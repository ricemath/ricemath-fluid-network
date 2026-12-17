#!/usr/bin/env bash
# Network preparation belongs here; tools/gate.sh remains offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl \
  libtest2-suite-perl octave perltidy r-base-dev r-cran-testthat wine wine64
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 miss_hit==0.9.44 \
  maturin==1.9.6 pytest==8.4.2 PyYAML==6.0.2
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  eslint@9 prettier@3 typescript@5.9.3 typescript-eslint@8 @types/node@22
export GOMAXPROCS=2 GOFLAGS='-p=2'
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
nice -n 10 cargo fetch --locked
nice -n 10 cargo fetch --locked --manifest-path capi/Cargo.toml
nice -n 10 cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
