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

Package inventory from `cargo package --offline --locked --list --allow-dirty`
(preparation checkout, publication still disabled). Cargo synthesizes `.cargo_vcs_info.json`
and `Cargo.toml.orig` for packaging. The worker notes are included by the current defaults.

Both `tests/fixtures/` and `tools/` are included. The 11 fixture files total
346,857 bytes (uncompressed), including eight `.inp` files totaling 3,117 bytes.
The owner decides whether the release package keeps these files.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-b42ca9c8b8a94aec9e560efe1e6f887a.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/darcy.yaml`
- `spec/demand.yaml`
- `spec/eps.yaml`
- `spec/gga.yaml`
- `spec/headloss.yaml`
- `spec/inp.yaml`
- `spec/law.yaml`
- `spec/manning.yaml`
- `spec/minor.yaml`
- `spec/pump.yaml`
- `spec/tank.yaml`
- `src/darcy.rs`
- `src/demand.rs`
- `src/eps.rs`
- `src/error.rs`
- `src/float.rs`
- `src/gga.rs`
- `src/headloss.rs`
- `src/inp.rs`
- `src/law.rs`
- `src/lib.rs`
- `src/linalg.rs`
- `src/manning.rs`
- `src/minor.rs`
- `src/model.rs`
- `src/pump.rs`
- `src/tank.rs`
- `tests/common/mod.rs`
- `tests/darcy.rs`
- `tests/demand.rs`
- `tests/eps.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/bad_node.inp`
- `tests/fixtures/bad_number.inp`
- `tests/fixtures/bad_status.inp`
- `tests/fixtures/bad_units.inp`
- `tests/fixtures/before_section.inp`
- `tests/fixtures/few_fields.inp`
- `tests/fixtures/net_1.inp`
- `tests/fixtures/net_2.inp`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/gga.rs`
- `tests/headloss.rs`
- `tests/inp.rs`
- `tests/law.rs`
- `tests/manning.rs`
- `tests/minor.rs`
- `tests/pump.rs`
- `tests/replay_guard.rs`
- `tests/tank.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

## crates.io package

Gate step `crates.io package: file list and size` output on this tree:
`crates.io package: ok, 100 files, archive 234729 bytes`.

Extra paths in `Cargo.toml` `include` (tuple `EXTRA` of the gate step), with the test that reads each:

- `/tools/gate.sh`: `tests/lint_standard.rs`, `tests/fn_docs.rs` (`include_str!`)
- `/tools/lint/check_lints.py`: `tests/lint_standard.rs`
- `/tools/lint/check_fn_docs.py`: `tests/fn_docs.rs`
- `/tools/lint/baseline.txt`, `/tools/lint/tsconfig.lint.json`: `tests/wasm_js_lint.rs`
- `/docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!`)
- `/docs/guide/**`: `tests/doc_examples.rs`
- `/docs/sverif/report.md`, `/docs/sverif/followups.md`: `tests/sverif.rs` (`include_str!`)
- `/docs/validation-report.json`: `examples/validation_report.rs` (`include_str!`)
- `/capi/examples/example.c`, `/wasm/js/example.mjs`: `tests/sverif.rs`
- `/wasm/js/fluid-network.js`, `/wasm/js/fluid-network.d.ts`: `tests/wasm_js_lint.rs`

Cargo does not pack the `capi/` and `wasm/` paths: those folders hold their own `Cargo.toml`
(workspace members), and cargo never packs a file in a sub-package folder.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-fluid-network`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-fluid-network-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository Settings, Environments: create the environment `crates-io` with required
   reviewers.
3. Push a tag `v<version>` equal to the `Cargo.toml` version; `.github/workflows/release.yml` checks
   the tag, runs the gate and `cargo publish --dry-run`, and publishes only a version that is not on
   crates.io.

Proof (run once, not a gate step), 2026-12-07:

- `cargo package --allow-dirty --offline`, last line:
  `    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.46s` (passes).
- `cargo test --offline --no-fail-fast` in a copy of `package/ricemath-fluid-network-0.1.0/` outside
  the repository, last line: `error: 4 targets failed:` (FAILS). The failing tests are repository
  checks, not crate checks:
  - `doc_examples::given_package_when_searching_then_metadata_is_bounded_and_discoverable`: cargo
    rewrites the packed `Cargo.toml` (`keywords` becomes a multi-line array).
  - `doc_examples::given_readme_and_guides_when_following_links_then_local_targets_exist`:
    `README.md` links to `docs/go.md` and other documents outside the crate.
  - `lint_standard::repository_and_required_mutations_pass_self_test`: the checker scans the whole
    repository.
  - `sverif::public_types_fields_constants_and_examples_crosswalk_matches_report`,
    `wasm_js_lint::fluid_network_js_has_no_listed_tsc_findings`: need `capi/` and `wasm/` files
    that cargo cannot pack.
  An include-list change cannot fix these tests. This is an open point for the owner (see
  `NEEDS_OWNER.json` of this change).
