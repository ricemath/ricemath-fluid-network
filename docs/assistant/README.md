# Assistant function catalog

`functions.json` describes the plain functions exported by `pyrmathfluidnetwork`.
Forms belong to the base entry. The catalog includes Python functions, compiled
functions, and bound callable adapters, but excludes classes and imported modules.
The groups organize quantities rather than endorsing a network design.

Facts come from `README.md`, `docs/pages/functions.md`, `docs/python.md`,
`docs/methods/`, and `docs/bibliography/functions.toml`. A published source key
retains that register's provenance; it does not claim that a source was read here.
`definition` and `derivation` retain the register's distinction.

Run from the repository root after building the C library:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidnetwork --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidnetwork --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathfluidnetwork
```

The write mode executes examples and updates both copies. Review the results
against the function documentation. Units are SI unless a field explicitly retains
file units. Compound records list their component units in their meaning. The
unit `1` denotes a dimensionless quantity, count, flag, enumeration, text or None.
None is the Python result of an in-place operation; its output buffers are
identified in the input and output meanings. Linear systems use caller-selected,
consistent units for matrix coefficients, right-hand sides and solutions.

Examples use ordinary JSON records for ctypes structures. A slice is a JSON list;
the checker constructs its typed storage and keeps it alive through the call.
A callback example names the pipe fields of a Hazen-Williams loss rule. It never
evaluates code from JSON. Pair-valued arrays become tuples as required by ctypes.
The `index` parameter of section readers represents variadic indices: an integer
for a pump or valve and an empty list for the TIMES section.

Controls accept four record arrays followed by variadic `extra` arguments:
time controls use `[previous, has_previous, time, links]`, pressure controls use
`[heads, links]`, and rules use `[heads, time, links]`. Times are in s and heads
in m. Links are flat `[open, setting]` pairs. Setting units depend on the link.
Simple-control and rule encodings are documented in `docs/expansion/x30/`.

`questions.tsv` contains user questions and expected functions. The check uses the
supplied weighted word search and requires each target in the first three hits.
Missing entries, incorrect example results and failed searches are deliberately
introduced by the self-test. The repository gate also runs Rust tests in
`tests/assistant/catalog.rs`; the resource test opens the installed wheel through
`importlib.resources.files`, with isolated Python imports, and compares bytes.
