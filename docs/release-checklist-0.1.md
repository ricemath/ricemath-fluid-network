# Owner checklist for release 0.1

Release 0.1 is ready for the owner's decision; it is not yet published. The steps below are
for the owner. This preparation run keeps `publish = false`, makes no tag and publishes nothing.

1. Confirm the 0.1 scope and scope cuts in `PLAN.md`, and the README disclaimer: the results
   depend on the model and caller data; an engineer checks every result used for a real system.
2. Confirm the EPANET format note: the supported subset was written from memory, defined by
   the module doc, and not checked against the manual. Confirm the open points below.
3. Review the package inventory and fixture size below; decide whether to include fixtures and tools.
4. Remove `publish = false` from `Cargo.toml` when authorizing the first publish.
5. Run `nice -n 10 tools/gate.sh`; require exit 0 and the last line `GATE GREEN`.
6. Run `cargo package --offline --locked --list` on the clean release checkout; review the final inventory.
7. Run `cargo publish --dry-run` and review its result.
8. Run `cargo publish`.
9. Tag the published release `v0.1.0`.

Open points from `PLAN.md` ("Not measured or not done in the seed"):

- All citations remain `read: none`, with locator `missing`; no book or paper was read. The
  input format subset has not been compared with the EPANET manual.
- `linalg::ldlt_solve` has unit tests and indirect solver coverage, but no fixture rows of its own.
- MSRV 1.85 is declared and checked by clippy compatibility lint; no 1.85 toolchain build.
- No CI workflow file; adding one is an owner step. Speed and the wider platform matrix are unmeasured.
- The seed's missing-function/tolerance item is resolved by the implemented modules, fixture
  replays and committed validation report. It is retained in PLAN as seed history.

Package inventory follows after the release document updates.
