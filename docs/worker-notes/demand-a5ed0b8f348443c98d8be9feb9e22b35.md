# Worker notes: FNET-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER

Plan: add capi/build.rs (SONAME / install name), a Linux test in capi/tests/ that reads SONAME with readelf and links a small program by full path, two new steps in .github/workflows/c-release.yml, one doc line and one changelog line.
Gate: do not run full tools/gate.sh; run only the focused test.
- 18:09 wrote capi/build.rs; next: capi/tests/soname_linux.rs, workflow steps
- 18:09 soname test passes (2 tests, 0.5s); workflow steps added; next: docs/changelog, workflow test
- 18:10 docs/c-api.md sentence and CHANGELOG line added; workflow test 8/8 pass; soname test 2/2 pass
- 18:10 last: committed; stopping, gate not run (time limit)
