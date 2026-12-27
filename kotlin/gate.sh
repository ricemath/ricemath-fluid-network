#!/usr/bin/env bash
# Kotlin package: wrapper files, tests over the C library, and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "FAIL: Kotlin: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
test -f "$stdlib" || fail "kotlin-stdlib.jar is not in $kotlin_home/../lib"
stdlib=$(readlink -f "$stdlib")

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-fluid-network-capi
lib="$PWD/target/release/libricemath_fluid_network_capi.so"
test -f "$lib" || fail "$lib was not built"

out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/tests" "$out/example"
# The replay data are the files of the repository that the Java replay reads; no command writes them.
test -s tests/fixtures/values.tsv || fail "tests/fixtures/values.tsv is missing"
test -s tests/fixtures/values_f32.tsv || fail "tests/fixtures/values_f32.tsv is missing"

javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/fluidnetwork/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/tests" kotlin/src/test/kotlin/TestMain.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-network.lib="$lib" -cp "$out/java:$out/classes:$out/tests:$out/example/classes:$stdlib" "$@"
}
for t in coverage replay errors page; do
  run TestMainKt "$t"
done

# The example of the page and its output.
awk '/^```kotlin$/ { if (!done) b = 1; next } b && /^```$/ { b = 0; done = 1; next } b { print }' kotlin/README.md > "$out/example/Example.kt"
awk '/^Output:$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' kotlin/README.md > "$out/example/expected.txt"
test -s "$out/example/Example.kt" || fail "the page has no Kotlin example"
test -s "$out/example/expected.txt" || fail "the page has no output of the example"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
run ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin: tests and the example of the page passed"
