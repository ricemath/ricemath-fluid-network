step "languages: each language has each function of the C header (standard-library check)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
step "C library: exported names equal the names of the header"
cargo build --offline --locked $J --release -p ricemath-fluid-network-capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fluid_network_capi.so
