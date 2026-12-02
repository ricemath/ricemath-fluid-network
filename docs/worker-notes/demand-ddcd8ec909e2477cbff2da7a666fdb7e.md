Port the Rust model types and validation helpers into the two assigned Go files.
Write Go tests first, preserving validation order and error input names.
Use existing generated fixtures and replay helpers where the Rust model tests do.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
