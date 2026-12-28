#!/usr/bin/env bash
# Visual Basic package: tests over the C# assembly and the C library, and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Visual Basic: $*" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-fluid-network-capi
lib="$PWD/target/release/libricemath_fluid_network_capi.so"
test -f "$lib" || fail "$lib was not built"

# The replay data are the files of the repository that the C# tests read; no command writes them.
for f in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv tests/data/uncertain_reference.tsv; do
  test -s "$f" || fail "$f is missing"
done

out=target/vb
python3 -I -c 'import shutil; shutil.rmtree("target/vb", ignore_errors=True)'
mkdir -p "$out/nosrc"
nosrc="$PWD/$out/nosrc"

# The example of the page and its output.
awk '/^```vb$/ { if (!done) b = 1; next } b && /^```$/ { b = 0; done = 1; next } b { print }' vb/README.md > "$out/page-example.vb"
awk '/^Output:$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' vb/README.md > "$out/expected.txt"
test -s "$out/page-example.vb" || fail "the page has no Visual Basic example"
test -s "$out/expected.txt" || fail "the page has no output of the example"
diff -u "$out/page-example.vb" vb/example/Program.vb || fail "the example of the page differs from vb/example/Program.vb"

for p in vb/tests/RiceMath.FluidNetwork.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$p" -p:RestoreSources="$nosrc"
  dotnet build "$p" -c Release --no-restore -warnaserror
done

export RICEMATH_FLUID_NETWORK_LIB="$lib"
dotnet "$out/RiceMath.FluidNetwork.Vb.Tests/bin/Release/net10.0/RiceMath.FluidNetwork.Vb.Tests.dll"
dotnet "$out/Example/bin/Release/net10.0/Example.dll" > "$out/actual.txt"
diff -u "$out/expected.txt" "$out/actual.txt"
echo "Visual Basic: tests and the example of the page passed"
