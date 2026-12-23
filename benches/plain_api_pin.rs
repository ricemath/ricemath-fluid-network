//! Writes the pin data of `tests/plain_api_unchanged.rs` to standard output.
//! Run: `cargo bench -q --bench plain_api_pin > tests/data/plain_api.txt`

#[path = "../tests/plain_api_unchanged.rs"]
mod pin;

fn main() {
    print!("{}", pin::render());
}
