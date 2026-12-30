step "basics: files, one version, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "parts list (SBOM) and pkg-config file of the C library"
basics_tmp="$(mktemp -d)"
python3 -I tools/make_sbom.py ricemath-fluid-network-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_fluid_network_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_fluid_network_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_fluid_network_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
  $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_fluid_network_capi) \
  -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > "$basics_tmp/example.txt"
diff -u target/capi/expected.txt "$basics_tmp/example.txt"
