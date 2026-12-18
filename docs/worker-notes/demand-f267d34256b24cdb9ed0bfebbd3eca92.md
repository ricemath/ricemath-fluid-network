Fixed the 22 listed sites in go/ and python/ by hand (no signature change). Baselines hold no lines for these files, so none lowered.
Go: gofmt clean, go vet and go test pass. Ruff passes on both Python files; check_lints.py ok. Next: tools/gate.sh.
