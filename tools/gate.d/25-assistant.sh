step "assistant descriptions, examples, search and package resource"
PYTHONPATH=python RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" \
  python3 tools/check_assistant.py pyrmathfluidnetwork --self-test
PYTHONPATH=python RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" \
  python3 tools/check_assistant.py pyrmathfluidnetwork
CARGO_MANIFEST_DIR="$PWD" rustc --edition=2024 --test tests/assistant/catalog.rs -o target/assistant-tests
target/assistant-tests
