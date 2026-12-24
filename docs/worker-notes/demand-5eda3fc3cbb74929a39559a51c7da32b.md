# Worker notes demand-5eda3fc3cbb74929a39559a51c7da32b
- Plan: replace .github/workflows/release.yml with the owner's text (pins kept).
- Update the release.yml tests in .github/workflows/gate-prerequisites.mjs to the new contract (no secrets., id-token only in publish-crate, environment crates-io, check job without tools/gate.sh, pinned actions).
- Fix stale 'not released / not on CPAN / go get does not work' sentences in README.md, docs/go.md, go/README.md, go/INSTALL.md, docs/perl.md, perl/README.md; fix CHANGELOG.md unreleased Go sentence; release docs only if they have the old sentences.
- Then run tools/gate.sh and confirm GATE GREEN.
