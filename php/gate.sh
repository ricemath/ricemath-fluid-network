#!/usr/bin/env bash
# Gate of the PHP package: generated files, build of the C library, syntax, tests, page example.
set -euo pipefail
here=${BASH_SOURCE[0]}
case "$here" in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: the version is older than 8.2" >&2; exit 1; }
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the ffi extension is not loaded" >&2; exit 1; }

echo "PHP: generated files are up to date"
python3 -I tools/gen_php.py --check

echo "PHP: build of the C library"
cargo build --release --offline --locked -p ricemath-fluid-network-capi
case "$(uname -s)" in
  Darwin) lib_file=libricemath_fluid_network_capi.dylib ;;
  *) lib_file=libricemath_fluid_network_capi.so ;;
esac
lib="$PWD/target/release/$lib_file"
test -f "$lib" || { echo "PHP: the library $lib was not built" >&2; exit 1; }

echo "PHP: syntax"
while IFS= read -r file; do php -l "$file" >/dev/null; done < <(find php/src php/tests -name '*.php' | sort)

echo "PHP: tests"
php_run() { RICEMATH_FLUID_NETWORK_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "$@"; }
for t in coverage replay errors loader page; do
  php_run "php/tests/$t.php"
done

echo "PHP: example of the page, output as in the page"
python3 -I -c 'import shutil; shutil.rmtree("target/php", ignore_errors=True)'
mkdir -p target/php/vendor
cat > target/php/vendor/autoload.php <<AUTOLOAD
<?php
spl_autoload_register(static function (string \$class): void {
    \$prefix = 'RiceMath\\\\FluidNetwork\\\\';
    if (str_starts_with(\$class, \$prefix)) {
        require '$PWD/php/src/' . substr(\$class, strlen(\$prefix)) . '.php';
    }
});
AUTOLOAD
awk '/^<!-- example: php -->$/ { m = 1; next } m && /^```php$/ { b = 1; next } b && /^```$/ { exit } b { print }' php/README.md > target/php/example.php
awk '/^<!-- expected output of the example -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' php/README.md > target/php/expected.txt
test -s target/php/example.php
test -s target/php/expected.txt
php_run target/php/example.php > target/php/example.txt
diff -u target/php/expected.txt target/php/example.txt
echo "PHP: ok"
