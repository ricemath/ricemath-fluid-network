#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have required rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /d <<cut 13 chars by kit>>
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev <<cut 9 chars by kit>>
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt and goimports"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-network-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
if have nm; then
  nm -D --defined-only target/release/libricemath_fluid_network_capi.so | awk '$3 ~ /^rm_fluidnetwork_/ { print $3 }' | sort > target/capi/exported.txt
  sed -n 's/^.*\b\(rm_fluidnetwork_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_fluidnetwork.h | sort > target/capi/declared.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_fluidnetwork.h"\n' > target/capi/header.c
if have cc; then cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header.c; fi
if have c++; then c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header.c; fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/c-api.md > target/capi/expected.txt
  test -s target/capi/expected.txt
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/example-static
  target/capi/example-static > target/capi/example-static.txt
  diff -u target/capi/expected.txt target/capi/example-static.txt
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_network_capi -ldl -lpthread -lm -o target/capi/example-shared
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.txt
  diff -u target/capi/expected.txt target/capi/example-shared.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-network-wasm
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm target/wasm/
    node wasm/tests/check-types.mjs
    cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/wasm/fixture_results.tsv
    node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
  fi
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    node wasm/js/example.mjs target/wasm/ricemath_fluid_network_wasm.wasm > target/wasm/example.txt
    awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/wasm.md > target/wasm/expected.txt
    test -s target/wasm/expected.txt
    diff -u target/wasm/expected.txt target/wasm/example.txt
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
  fi
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" RICEMATH_FLUID_NETWORK_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovide <<cut 14 chars by kit>>
else
  echo "SKIPPED: pytest is not installed"
fi

printf '\nGATE GREEN\n'

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed -35 bytes)
