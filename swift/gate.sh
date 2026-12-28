#!/usr/bin/env bash
# Swift package: wrapper files, tests over the C library, and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]}
case "$here" in */*) dir=${here%/*} ;; *) dir=. ;; esac
cd "$dir/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Swift: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-fluid-network-capi
lib="$PWD/target/release/libricemath_fluid_network_capi.so"
test -f "$lib" || fail "$lib was not built"

# The replay data are the files of the repository that the Java replay reads; no command writes them.
test -s tests/fixtures/values.tsv || fail "tests/fixtures/values.tsv is missing"
test -s tests/fixtures/values_f32.tsv || fail "tests/fixtures/values_f32.tsv is missing"

out="$PWD/target/swift"
mkdir -p "$out/page"
flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")

swift test "${flags[@]}" 2>&1 | tee "$out/test.log"
if grep -Eq "Test Case .* skipped" "$out/test.log"; then fail "a test was skipped"; fi
count=$(grep -E "Executed [0-9]+ tests?," "$out/test.log" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?,.*/\1/')
test -n "$count" || fail "the output has no line Executed N tests"
test "$count" -gt 0 || fail "no test was executed"

# The example of the page and its output.
awk '/^```swift$/ { if (!done) b = 1; next } b && /^```$/ { b = 0; done = 1; next } b { print }' swift/README.md > "$out/page/main.swift"
awk '/^Output:$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' swift/README.md > "$out/page/expected.txt"
test -s "$out/page/main.swift" || fail "the page has no Swift example"
test -s "$out/page/expected.txt" || fail "the page has no output of the example"
diff -u "$out/page/main.swift" swift/Sources/RiceMathFluidNetworkExample/main.swift || fail "the example of the page is not the program RiceMathFluidNetworkExample"
swift build "${flags[@]}" --product RiceMathFluidNetworkExample
"$(swift build "${flags[@]}" --show-bin-path)/RiceMathFluidNetworkExample" > "$out/page/actual.txt"
diff -u "$out/page/expected.txt" "$out/page/actual.txt"
echo "Swift: $count tests and the example of the page passed"
