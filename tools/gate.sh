#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# Check prerequisites before review scoping, generated files or builds.
# Ada tools installed outside the ordinary executable folders use this location.
export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:-/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr}"
export RICEMATH_REPO_TESTS=1

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; exit 1; }

# Report every missing prerequisite in one pass. Never invoke an absent interpreter.
require_tools() {
  local missing=0 tool target installed module component package found dir
  local -a gpr_dirs=()
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      # A compiler installed with its target prefix is also supported.
      if [ "$tool" = gfortran ] && command -v x86_64-conda-linux-gnu-gfortran >/dev/null 2>&1; then
        continue
      fi
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        if [[ $'\n'"$installed"$'\n' != *$'\n'"$target"$'\n'* ]]; then
          printf 'MISSING TOOL: Rust target %s\n' "$target" >&2
          missing=1
        fi
      done
    else
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      if ! cargo "$component" --version >/dev/null 2>&1; then
        [ "$component" != fmt ] || component=rustfmt
        printf 'MISSING TOOL: Rust component %s\n' "$component" >&2
        missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl "-M$module" -e1 >/dev/null 2>&1; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pip pytest yaml venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "library($module)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R package %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  for package in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$package" ]; then
      printf 'MISSING TOOL: JavaScript package %s\n' "$package" >&2
      missing=1
    fi
  done
  found=0
  IFS=: read -r -a gpr_dirs <<< "$GPR_PROJECT_PATH"
  for dir in "${gpr_dirs[@]}"; do
    [ ! -f "$dir/aunit.gpr" ] || found=1
  done
  if [ "$found" -eq 0 ]; then
    printf 'MISSING TOOL: Ada project AUnit (aunit.gpr)\n' >&2
    missing=1
  fi
  [ "$missing" -eq 0 ] || exit 1
}
require_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier maturin R Rscript \
  python3 gprbuild gnatformat gnatcheck gnatprove qemu-aarch64 aarch64-linux-gnu-gcc \
  fpm gfortran cobc npm java javac javadoc jar dotnet kotlinc php swift gofmt podchecker readelf

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
# Keep tool caches writable in restricted checkouts.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/cache}"
export npm_config_cache="${npm_config_cache:-$PWD/target/npm-cache}"
J="-j 2"

# Scratch, build and compiled output must never be tracked. The check uses bash builtins only, so it
# also runs in a copy of this script whose PATH holds no other tools. With git it reads `git ls-files`;
# without git it walks the copy and leaves out target/.
check_scratch_files() {
  step "Repository: no tracked scratch or build files"
  local -a files=()
  local f
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    while IFS= read -r f; do files+=("$f"); done < <(git ls-files)
  else
    shopt -s globstar nullglob dotglob
    for f in **; do
      [ -f "$f" ] || continue
      case "$f" in target/*) continue ;; esac
      files+=("$f")
    done
    shopt -u globstar nullglob dotglob
  fi
  local re='(\.orig$|\.tmp$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|(^|/)perl/blib/|(^|/)perl/pm_to_blib$|(^|/)perl/MYMETA\.|(^|/)python/build/|(^|/)obj/|\.(o|so|a|dll|exe|class|pyc)$)'
  local bad=0
  for f in ${files[@]+"${files[@]}"}; do
    if [[ $f =~ $re ]]; then
      printf 'gate: ERROR: tracked scratch or build file: %s\n' "$f" >&2
      bad=1
    fi
  done
  [ "$bad" -eq 0 ] || fail "remove the files listed above from git (git rm --cached) and ignore them"
}
check_scratch_files

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "third-party compiled crate licence notices"
python3 -I tools/third_party_notices.py --check

step "vendored number core: snapshot hashes (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
node --test tests/gate_simd.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses: ]]; then
      if [[ ! "$line" =~ ^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]].*$ ]]; then
        fail "workflow action must use a full commit hash and tag: $workflow: $line"
      fi
    fi
  done < "$workflow"
done
shopt -u nullglob
step "workflow action pins: retired PyPI publish pin and 40-hex refs (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "workflow files name no retired macOS runner"
python3 -I tools/check_workflow_runners.py --self-test
python3 -I tools/check_workflow_runners.py
step "npm workflow: publish only from tag npm-v* and environment npm; manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
step "PyPI publish job in wheels.yml: tag trigger, needs, environment, id-token, pins"
python3 -I - <<'PY_WHEELS'
import re
import sys

path = ".github/workflows/wheels.yml"
text = open(path, encoding="utf-8").read()
lines = text.splitlines()


def fail(msg):
    sys.stderr.write(f"gate: ERROR: {path}: {msg}\n")
    sys.exit(1)


# Triggers: py-v* tag only, plus workflow_dispatch; no v* tag trigger.
tag_lines = re.findall(r"^\s*tags:\s*\[(.*)\]\s*$", text, re.M)
if tag_lines != ["'py-v*'"]:
    fail(f"tag trigger must be exactly ['py-v*'], found {tag_lines}")
if not re.search(r"^  workflow_dispatch:\s*$", text, re.M):
    fail("workflow_dispatch trigger is missing")

# Split into top-level jobs.
jobs = {}
current = None
in_jobs = False
for line in lines:
    if re.match(r"^jobs:\s*$", line):
        in_jobs = True
        continue
    if not in_jobs:
        continue
    m = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
    if m:
        current = m.group(1)
        jobs[current] = []
        continue
    if current is not None:
        jobs[current].append(line)

if "publish" not in jobs:
    fail("job publish is missing")
# A job whose artifacts are all named extra- is not published; publish need not wait for it.
def extra_only(body):
    names = re.findall(r"^\s+name:\s*(\S+)", "\n".join(body), re.M)
    uploads = [n for n in names if n.startswith(("wheels-", "extra-"))]
    return bool(uploads) and all(n.startswith("extra-") for n in uploads)


build_jobs = [name for name in jobs if name != "publish" and not extra_only(jobs[name])]
if not build_jobs:
    fail("no build job before publish")
publish = "\n".join(jobs["publish"])

needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
if not needs:
    fail("publish has no needs")
needed = [n.strip() for n in needs.group(1).strip("[]").split(",")]
for name in build_jobs:
    if name not in needed:
        fail(f"publish does not need build job {name}")

if not re.search(r"^    runs-on:\s*ubuntu-24\.04\s*$", publish, re.M):
    fail("publish must run on ubuntu-24.04")
if "refs/tags/py-v" not in publish or "startsWith(github.ref" not in publish:
    fail("publish must run only when github.ref starts with refs/tags/py-v")
if not re.search(r"^      name:\s*pypi\s*$", publish, re.M):
    fail("publish environment must be pypi")
if "https://pypi.org/p/pyrmathfluidnetwork" not in publish:
    fail("publish environment url must be https://pypi.org/p/pyrmathfluidnetwork")

# id-token: write only in publish.
for name, body in jobs.items():
    if name != "publish" and any("id-token" in line for line in body):
        fail(f"job {name} must not have id-token")
if not re.search(r"^      id-token:\s*write\s*$", publish, re.M):
    fail("publish must have id-token: write")

# Version check against the tag, and the dist file names.
if "python/pyproject.toml" not in publish or "GITHUB_REF_NAME#py-v" not in publish:
    fail("publish must check the pyproject version against the tag")
if "pyrmathfluidnetwork-*" not in publish:
    fail("publish must check the dist file names")
if not re.search(r"^          packages-dir:\s*dist\s*$", publish, re.M) and \
        not re.search(r"^          packages-dir: dist\s*$", publish, re.M):
    fail("publish must publish with packages-dir: dist")
if "pypa/gh-action-pypi-publish@" not in publish:
    fail("publish must use pypa/gh-action-pypi-publish")

# Every uses: line is pinned to a 40-hex commit with a version comment.
for line in lines:
    if re.match(r"^\s*(-\s+)?uses:", line):
        if not re.match(r"^\s*(-\s+)?uses:\s+\S+@[0-9a-f]{40}\s+#\s+(v\S+|stable)\s*$", line):
            fail(f"uses line is not pinned to 40 hex with a version comment: {line}")
PY_WHEELS
step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
import sys
from pathlib import Path

try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    # Read only the scalar fields of this repository's CFF form, without YAML dependencies.
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(r"(?:\s*-\s*)?\s*([a-z-]+):\s*(.*?)\s*", line)
        if match:
            key, value = match.groups()
            fields.setdefault(key, []).append(value)
    for key, expected in (("cff-version", "1.2.0"), ("license", "MIT OR Apache-2.0")):
        values = fields.get(key, [])
        if len(values) != 1 or values[0].strip('"') != expected:
            raise ValueError(f"CITATION.cff requires {key}: {expected}")
    titles = fields.get("title", [])
    if len(titles) != 1 or not titles[0]:
        raise ValueError("CITATION.cff requires a title")
    title = json.loads(titles[0]) if titles[0].startswith('"') else titles[0]
    if not title or metadata["title"] != title:
        raise ValueError("release titles must match and be nonempty")
    if metadata["license"] != "MIT OR Apache-2.0":
        raise ValueError(".zenodo.json requires the dual license")
    for key in ("orcid", "doi", "date-released"):
        if any(value != '""' for value in fields.get(key, [])):
            raise ValueError(f"CITATION.cff {key} must be absent or an empty string")
    for key in ("doi", "publication_date"):
        if metadata[key] != "":
            raise ValueError(f".zenodo.json {key} must be an empty string")
    if not isinstance(metadata["creators"], list) or not metadata["creators"]:
        raise ValueError(".zenodo.json requires creators")
    if any(creator["orcid"] != "" for creator in metadata["creators"]):
        raise ValueError(".zenodo.json creator orcid must be an empty string")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"release files: {error}")
print("release files: ok")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# The extra paths of the Cargo.toml `include` list: files that a test or the build reads.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    sys.exit(f"crates.io package: cannot run cargo package --list: {error}")
if listing.returncode != 0:
    sys.exit(f"crates.io package: cargo package --list failed: {listing.stderr.strip()}")
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        sys.exit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        sys.exit(f"crates.io package: required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > 5000000:
    sys.exit(f"crates.io package: archive is {size} bytes, more than 5000000")
print(f"crates.io package: ok, {len(paths)} files, archive {size} bytes")
PY_PACKAGE

step "crates.io package: unpack and test it as a user gets it"
python3 -I -c 'import glob,os; [os.remove(p) for p in glob.glob("target/package/ricemath-fluid-network-*.crate")]'
# cargo package ignores [patch.crates-io] of the manifest, so the patch goes in on the command line.
core_patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
cargo package --no-verify --allow-dirty --offline --config "$core_patch"
package_status=0
python3 -I - "$PWD" "$core_patch" <<'PY_UNPACK' || package_status=$?
import atexit
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = sys.argv[1]
tmp = tempfile.mkdtemp(prefix="fluid-package-test-")
atexit.register(shutil.rmtree, tmp, True)
crates = glob.glob(os.path.join(repo, "target", "package", "ricemath-fluid-network-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
unpacked = os.path.join(tmp, "unpacked")
os.mkdir(unpacked)
with tarfile.open(crates[0]) as tar:
    tar.extractall(unpacked, filter="data")
folders = glob.glob(os.path.join(unpacked, "ricemath-fluid-network-*"))
if len(folders) != 1:
    sys.exit("package test: the package has no single top folder")
bin_dir = os.path.join(tmp, "bin")
os.mkdir(bin_dir)
for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
    path = shutil.which(tool)
    if path:
        os.symlink(path, os.path.join(bin_dir, tool))
for tool in ("python3", "node", "git"):
    script = os.path.join(bin_dir, tool)
    with open(script, "w") as handle:
        handle.write(f'#!/bin/sh\necho "{tool} is not available in the package test" >&2\nexit 127\n')
    os.chmod(script, 0o755)
# This copy of the core is only for this test: the core is not on the index yet.
core_rel = os.path.join("vendor", "generated", "num-core")
shutil.copytree(os.path.join(repo, core_rel), os.path.join(folders[0], core_rel))
env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=os.path.join(repo, "target", "package-test"))
# This is a standalone package check, without repository tools.
env.pop("RICEMATH_REPO_TESTS", None)
# The unpacked folder is new on each run, and the tests bake its path in (CARGO_MANIFEST_DIR): drop the old build of the package.
subprocess.run(["cargo", "clean", "--offline", "-p", "ricemath-fluid-network", "--config", sys.argv[2]], cwd=folders[0],
               env=env, capture_output=True, text=True, check=False)
result = subprocess.run(["cargo", "test", "--offline", "--config", sys.argv[2]], cwd=folders[0], env=env,
                        capture_output=True, text=True, check=False)
total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
if result.returncode != 0:
    print(result.stdout)
    print(result.stderr)
    sys.exit("package test: cargo test failed in the unpacked package")
print(f"package test: {total} tests passed in the unpacked package")
if total == 0:
    sys.exit("package test: no test ran")
PY_UNPACK
[ "$package_status" -eq 0 ] || fail "the unpacked package does not pass its tests"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: sources and methods of public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "public functions have required rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files to check"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!docs/worker-notes/git-msg.txt' ':!docs/planning/'; then echo "old Python name prefix: rename to pyrmath"; exit 1; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo clippy and test --features simd (vector kernels)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd --test batch --test batch_simd --test benchmarks --bench batch

step "aarch64 NEON kernels: clippy, and batch tests under qemu-aarch64"
if rustup target list --installed | grep -qx aarch64-unknown-linux-gnu; then
  cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd -- -D warnings
  if command -v qemu-aarch64 >/dev/null 2>&1 && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
      cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd \
      --test batch --test batch_simd
  else
    command -v qemu-aarch64 >/dev/null 2>&1 || missing_tool qemu-aarch64
    missing_tool aarch64-linux-gnu-gcc
  fi
else
  missing_tool "Rust target aarch64-unknown-linux-gnu"
fi

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
for dir in fixtures data; do
  for copy in go/testdata/$dir/*; do
    orig="tests/$dir/$(basename "$copy")"
    cmp -s "$copy" "$orig" || fail "$copy differs from or has no match $orig"
  done
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
# One lock per machine: wait for another run of golangci-lint, do not fail with exit 3.
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: coverage of the uncertainty forms of the C header"
cargo test --offline --locked $J --test go_uncertainty_coverage
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
# Test the current checkout, including changes that are not committed yet.
tar -cf - go | tar -xf - -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/fluid-network &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"
ada_before=$(find ada -type f -exec sha256sum {} + | sort)
export ADA_BUILD_ROOT="$PWD/target/ada"
# gnatcheck writes its report (-o) into the object folder of the project and
# reads the rules file relative to the project folder, so the rules path is
# absolute. Each exit code other than 0 is red: print the findings, or the
# messages of the tool when there are none.
run_gnatcheck() {
  gc_log="$PWD/target/ada/gnatcheck.log"
  gc_status=0
  mkdir -p "$ADA_BUILD_ROOT/obj"
  : > "$ADA_BUILD_ROOT/obj/gnatcheck.out"
  nice -n 10 gnatcheck -P ada/ricemath_fluid_network.gpr -U -o gnatcheck.out \
    -rules -from="$PWD/ada/gnatcheck.rules" > "$gc_log" 2>&1 || gc_status=$?
  if [ "$gc_status" -ne 0 ]; then
    if [ -s "$ADA_BUILD_ROOT/obj/gnatcheck.out" ] && \
       grep -q 'cyclomatic\|Goto\|abort\|recursive' "$ADA_BUILD_ROOT/obj/gnatcheck.out"; then
      sed -n '/^3\. /,/^4\. /p' "$ADA_BUILD_ROOT/obj/gnatcheck.out"
    else
      tr '\r' '\n' < "$gc_log" | grep -v 'Units remaining'
    fi
    fail "Ada gnatcheck: exit $gc_status"
  fi
}
ada_step() {
  step "Ada: $1"
  if command -v gprbuild >/dev/null 2>&1 && command -v "$1" >/dev/null 2>&1; then
    if [ "$1" = gnatcheck ]; then run_gnatcheck; else nice -n 10 "$@"; fi
  else
    command -v gprbuild >/dev/null 2>&1 || missing_tool gprbuild
    missing_tool "$1"
  fi
}
ada_step gprbuild -p -j2 -P ada/ricemath_fluid_network.gpr
ada_step gnatformat --check ada/src/*.ad? ada/tests/*.ad?
ada_step gnatcheck
ada_step gnatprove -P ada/ricemath_fluid_network.gpr -j2 --level=2 \
  --mode=silver --checks-as-errors=on --warnings=error
step "Ada: AUnit tests for Float and Long_Float"
mkdir -p target/ada
ada_tests_gpr="$PWD/target/ada/tests.gpr"
printf '%s\n' 'with "aunit";' "with \"$PWD/ada/ricemath_fluid_network.gpr\";" \
  'project Tests is' "   for Source_Dirs use (\"$PWD/ada/tests\", \"$PWD/ada/examples\");" \
  "   for Object_Dir use \"$PWD/target/ada/tests/obj\";" \
  "   for Exec_Dir use \"$PWD/target/ada/tests/bin\";" '   for Main use ("run_tests.adb");' \
  '   package Compiler renames Ricemath_Fluid_Network.Compiler;' 'end Tests;' > "$ada_tests_gpr"
command -v gprbuild >/dev/null 2>&1 || missing_tool gprbuild
aunit_found=
IFS=: read -r -a gpr_dirs <<< "$GPR_PROJECT_PATH"
for gpr_dir in "${gpr_dirs[@]}"; do
  [ -f "$gpr_dir/aunit.gpr" ] && aunit_found=1
done
[ -n "$aunit_found" ] || missing_tool "Ada project AUnit (aunit.gpr)"
rm -rf "$PWD/target/ada/tests"
nice -n 10 gprbuild -p -j2 -P "$ada_tests_gpr"
ada_log="$PWD/target/ada/tests/run.out"
ada_status=0
target/ada/tests/bin/run_tests > "$ada_log" 2>&1 || ada_status=$?
cat "$ada_log"
[ "$ada_status" -eq 0 ] || fail "Ada AUnit tests failed (exit $ada_status)"
grep -E 'Total Tests Run: +[0-9]+' "$ada_log" || fail "Ada AUnit tests: no test count in the output"
[ "$ada_before" = "$(find ada -type f -exec sha256sum {} + | sort)" ] || \
  fail "Ada steps changed files under ada/"

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_keep.py --check
step "C library: each function in scope has an uncertainty form"
python3 -I tools/check_uncertain_scope.py
step "Excel XLL: each function with an uncertainty form has a _U worksheet function"
cargo test --offline --locked $J --test xll_coverage
cargo test --offline --locked $J --test xll_plain_coverage
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-network-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_fluid_network_capi.so | awk '$3 ~ /^rm_fluid_?network_/ { print $3 }' | sort > target/capi/exported.txt
cat capi/include/ricemath_fluidnetwork.h capi/include/ricemath_fluid_network_uncertain.h | sed -n 's/^.*\b\(rm_fluid_\?network_[a-z0-9_]*\)(.*/\1/p' | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_fluidnetwork.h"\n' > target/capi/header.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header.c
printf '#include "ricemath_fluid_network_uncertain.h"\n#include "ricemath_fluidnetwork.h"\n' > target/capi/header_u.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header_u.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header_u.c

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain_abi.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/uncertain_abi && target/capi/uncertain_abi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/propagate && target/capi/propagate tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/measured.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/measured && target/capi/measured tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/measured.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/measured_example

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/c-api.md > target/capi/expected.txt
test -s target/capi/expected.txt
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/capi/example-static
target/capi/example-static > target/capi/example-static.txt
diff -u target/capi/expected.txt target/capi/example-static.txt
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_network_capi -ldl -lpthread -lm -o target/capi/example-shared
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/expected.txt target/capi/example-shared.txt

step "R: C lint of the .Call wrappers (r/src)"
R_INC="-Icapi/include -isystem $(Rscript -e 'cat(R.home("include"))')"
# shellcheck disable=SC2086
gcc -std=gnu99 -Wall -Wextra -Werror -Wshadow -Wstrict-prototypes -Wformat=2 -Wundef -Wvla $R_INC -c r/src/wrap.c -o /dev/null
step "R: install the package, replay the fixtures, run the example of r/README.md"
mkdir -p target/r
r_tmp=$(mktemp -d)
mkdir "$r_tmp/lib"
cp -R r "$r_tmp/src"
RICEMATH_FLUIDNETWORK_INCLUDE="$PWD/capi/include" RICEMATH_FLUIDNETWORK_STATIC="$PWD/target/release/libricemath_fluid_network_capi.a" \
  nice -n 10 R CMD INSTALL --preclean -l "$r_tmp/lib" "$r_tmp/src"
R_LIBS="$r_tmp/lib" RICEMATH_FLUIDNETWORK_ROOT="$PWD" Rscript -e 'library(testthat); library(ricemathfluidnetwork); test_dir(commandArgs(TRUE), package = "ricemathfluidnetwork", load_package = "installed", stop_on_failure = TRUE)' "$r_tmp/src/tests/testthat"
awk '/^<!-- r example -->$/ { m = 1; next } m && /^```r$/ { b = 1; next } b && /^```$/ { exit } b { print }' r/README.md > target/r/example.R
awk '/^<!-- r example -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' r/README.md > target/r/expected.txt
test -s target/r/example.R
test -s target/r/expected.txt
R_LIBS="$r_tmp/lib" Rscript target/r/example.R | sed 's/ *$//' > target/r/example.txt
diff -u target/r/expected.txt target/r/example.txt
rm -rf "$r_tmp"

step "Fortran: the module is generated from the C header"
python3 -I fortran/tools/gen.py --check
step "Fortran: build the package, replay the fixtures, run the example of fortran/README.md"
# A conda install of gfortran has only the name with the target prefix.
FC=$(command -v gfortran || command -v x86_64-conda-linux-gnu-gfortran) || missing_tool gfortran
mkdir -p target/fortran
f_tmp=$(mktemp -d)
cp -R fortran/src fortran/test fortran/fpm.toml "$f_tmp/"
mkdir "$f_tmp/lib" "$f_tmp/example"
# Only the static library is in this folder, so the programs need no library path at run time.
cp target/release/libricemath_fluid_network_capi.a "$f_tmp/lib/"
awk '/^<!-- fortran example -->$/ { m = 1; next } m && /^```fortran$/ { b = 1; next } b && /^```$/ { exit } b { print }' fortran/README.md > "$f_tmp/example/readme.f90"
awk '/^<!-- fortran example -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' fortran/README.md > target/fortran/expected.txt
test -s "$f_tmp/example/readme.f90"
test -s target/fortran/expected.txt
f_flags=(--compiler "$FC" --flag "-Wall -fcheck=bounds" --link-flag "-L$f_tmp/lib")
(cd "$f_tmp" && RICEMATH_FLUIDNETWORK_ROOT="$OLDPWD" nice -n 10 fpm test "${f_flags[@]}")
(cd "$f_tmp" && nice -n 10 fpm run --example readme "${f_flags[@]}" > /dev/null)
f_example=$(find "$f_tmp/build" -type f -name readme -perm -u+x | head -n 1)
"$f_example" > target/fortran/example.txt
diff -u target/fortran/expected.txt target/fortran/example.txt
rm -rf "$f_tmp"

step "COBOL: build and run the -U checks of cobol/test/uncertain.cob"
command -v cobc >/dev/null 2>&1 || missing_tool cobc
mkdir -p target/cobol
cobc -x -j -fstatic-call -I cobol/copybooks -o target/cobol/uncertain cobol/test/uncertain.cob \
  target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm
step "COBOL: build and run the examples of cobol/README.md"
python3 -I cobol/tests/check_readme_examples.py
step "COBOL: build and run cobol/test/plain_more.cob, and the plain coverage test"
cobc -x -j -fstatic-call -I cobol/copybooks -o target/cobol/plain_more cobol/test/plain_more.cob \
  target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm
cargo test --test cobol_plain_coverage
step "Python: source package holds the Rust sources and no built library; install and replay"
command -v maturin >/dev/null 2>&1 || missing_tool maturin
# A stale built library of an earlier run must not enter the source package.
python3 -I -c 'import shutil; shutil.rmtree("python/pyrmathfluidnetwork/_lib", ignore_errors=True)'
python3 -I -c 'import shutil; shutil.rmtree("target/sdist", ignore_errors=True)'
mkdir -p target/sdist
bash tools/python/build_sdist.sh target/sdist
python3 -I - <<'PY_WORKFLOW_SDIST'
import re
import sys
from pathlib import Path

for workflow in Path(".github/workflows").glob("*.yml"):
    text = workflow.read_text(encoding="utf-8")
    if re.search(r"\bmaturin\s+sdist\b", text):
        sys.exit(f"sdist workflow must call tools/python/build_sdist.sh: {workflow}")
PY_WORKFLOW_SDIST
python3 -I - <<'PY_SDIST'
import glob
import sys
import tarfile

archives = glob.glob("target/sdist/*.tar.gz")
if len(archives) != 1:
    sys.exit(f"sdist: expected one archive, found {archives}")
with tarfile.open(archives[0]) as tar:
    all_names = tar.getnames()
names = [name.split("/", 1)[1] for name in all_names if "/" in name]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [name for name in names if name.endswith(banned)]
if bad:
    sys.exit(f"sdist: built files in the source package: {bad}")
for need in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
             "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "vendor/generated/num-core/Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if need not in names:
        sys.exit(f"sdist: missing {need}")
for license_name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    roots = [name for name in all_names if name.count("/") == 1 and name.endswith("/" + license_name)]
    if len(roots) != 1:
        sys.exit(f"sdist: expected one root {license_name}, found {roots}")
print(f"sdist: ok, {len(names)} files, no built library; three root licence files")
PY_SDIST
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/sdist/fixture_results.tsv
sdist_start=$SECONDS
bash tools/python/sdist_install_check.sh target/sdist target/sdist/fixture_results.tsv
[ "$((SECONDS - sdist_start))" -lt 120 ] || fail "the source package install check took more than 2 minutes"
step "Python: pyo3 module checks for free-threaded Python with the normal Python"
(cd python/pyo3 && cargo check --offline --locked --no-default-features --features free-threaded)

step "Python: wheel build, install and replay"
# The gate has no tool-availability skip: maturin (the build backend of python/pyproject.toml) is a prerequisite.
# The maturin command line tool builds the wheel (a pipx install has no maturin module for python3 -m pip).
command -v maturin >/dev/null 2>&1 || missing_tool maturin
mkdir -p target/wheels target/wheel-replay python/pyrmathfluidnetwork/_lib
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
find target/wheels -name 'pyrmathfluidnetwork-*.whl' -delete
# The ctypes layer of the wheel loads the C library of the release build above.
cp target/release/libricemath_fluid_network_capi.so python/pyrmathfluidnetwork/_lib/
(cd python && CARGO_TARGET_DIR="$PWD/../target/pyo3" \
  maturin build --release --offline --locked --compatibility linux --interpreter python3 -o ../target/wheels)
wheels=(target/wheels/pyrmathfluidnetwork-0.1.2-cp311-abi3-*.whl)
[ "${#wheels[@]}" -eq 1 ] && [ -f "${wheels[0]}" ] || fail "expected exactly one pyrmathfluidnetwork-0.1.2-cp311-abi3-*.whl"
case "${wheels[0]}" in *-any.whl) fail "the wheel must be platform specific: ${wheels[0]}" ;; esac
python3 -I - "${wheels[0]}" <<'PY_WHEEL_LICENCES'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        # maturin writes the license-files of pyproject.toml to <name>.dist-info/licenses/ (PEP 639).
        matches = [name for name in names
                   if name.endswith(".dist-info/" + filename)
                   or name.endswith(".dist-info/licenses/" + filename)]
        with open(filename, "rb") as root_file:
            expected = root_file.read()
        if len(matches) != 1 or wheel.read(matches[0]) != expected:
            sys.exit(f"wheel: {filename} does not match the root file")
print("wheel licences: ok")
PY_WHEEL_LICENCES
# A fresh virtual environment for every run: only the wheel provides pyrmathfluidnetwork.
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "${wheels[0]}"
step "Python: run the Rust and Python blocks of docs/pages/examples.md"
target/wheel-venv/bin/python - docs/pages/examples.md <<'PY_WORKED_EXAMPLES'
import contextlib
import io
import re
import sys
from pathlib import Path

page_path = Path(sys.argv[1])
page = page_path.read_text(encoding="utf-8")
sections = re.split(r"^## .+$", page, flags=re.MULTILINE)[1:]
if len(sections) < 3:
    raise SystemExit("worked examples page needs at least three examples")
for number, section in enumerate(sections, 1):
    blocks = {}
    for language in ("python", "text"):
        match = re.search(rf"```{language}\n(.*?)```", section, re.DOTALL)
        if match is None:
            raise SystemExit(f"example {number} has no {language} block")
        blocks[language] = match.group(1)
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        exec(compile(blocks["python"], f"{page_path}:example-{number}", "exec"), {})
    if output.getvalue() != blocks["text"]:
        raise SystemExit(f"example {number} printed output does not match its text block")
print(f"Python documentation examples: {len(sections)} passed")
PY_WORKED_EXAMPLES
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/wheel-replay/fixture_results.tsv
# From a folder outside python/, with no library override and no PYTHONPATH: the installed wheel is used.
(cd target/wheel-replay && env -u RICEMATH_FLUID_NETWORK_LIB -u PYTHONPATH \
  ../wheel-venv/bin/python -c 'import pyrmathfluidnetwork, pyrmathfluidnetwork._native as n, pyrmathfluidnetwork._native_pyo3 as p; assert "/wheel-venv/" in n.__file__ and p.__file__.endswith(".abi3.so"), (n.__file__, p.__file__)' \
  && env -u RICEMATH_FLUID_NETWORK_LIB -u PYTHONPATH RICEMATH_FLUID_NETWORK_RESULTS="$PWD/fixture_results.tsv" \
  PYRMATHFLUIDNETWORK_WHEEL="$PWD/../../${wheels[0]}" PYRMATHFLUIDNETWORK_ROOT="$PWD/../.." \
  ../wheel-venv/bin/python -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  ../../python/tests/test_replay.py ../../python/tests/test_bdd_pyo3_wheel.py ../../python/tests/test_threads_four.py ../../python/tests/test_gil_probe.py)

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fluid-network-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_network_wasm.wasm target/wasm/
step "npm package: licence files match the repository"
mkdir -p target/npm-package
cp target/wasm/ricemath_fluid_network_wasm.wasm LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
(cd wasm/js && npm pack --ignore-scripts --pack-destination "$PWD/../../target/npm-package" >/dev/null)
python3 -I - target/npm-package <<'PY_NPM_LICENCES'
import pathlib
import sys
import tarfile

archives = list(pathlib.Path(sys.argv[1]).glob("*.tgz"))
if len(archives) != 1:
    raise SystemExit(f"npm package: expected one archive, found {len(archives)}")
with tarfile.open(archives[0], "r:gz") as package:
    members = {pathlib.PurePosixPath(item.name).name: item for item in package.getmembers()}
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        item = members.get(filename)
        if item is None or package.extractfile(item).read() != pathlib.Path(filename).read_bytes():
            raise SystemExit(f"npm package: {filename} does not match the root file")
print("npm package licences: ok")
PY_NPM_LICENCES
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node wasm/tests/uncertain.mjs target/wasm/ricemath_fluid_network_wasm.wasm tests/data/uncertain_reference.tsv
node wasm/tests/eps_curve.mjs target/wasm/ricemath_fluid_network_wasm.wasm tests/data/eps_curve.tsv

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_network_wasm.wasm > target/wasm/example.txt
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { m = 1; next } m && /^```text$/ { b = 1; next } b && /^```$/ { exit } b { print }' docs/wasm.md > target/wasm/expected.txt
test -s target/wasm/expected.txt
diff -u target/wasm/expected.txt target/wasm/example.txt

step "Java: javac -Xlint:all -Werror, tests over the C library, javadoc -Xdoclint:all"
python3 -I -c 'import shutil; shutil.rmtree("target/java", ignore_errors=True)'
mkdir -p target/java/classes target/java/tests target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/tests $(find java/src/test/java -name '*.java' | sort)
for t in CoverageTest ReplayTest ErrorThreadTest PropagateTest ExamplesTest ControlsInpTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.fluid-network.lib="$PWD/target/release/libricemath_fluid_network_capi.so" -cp target/java/classes:target/java/tests "$t"
done
javadoc -Xdoclint:all -Werror -quiet -d target/java/doc $(find java/src/main/java -name '*.java' | sort)
step "Java jar: bundled platform replay, missing platform, and process cleanup"
java_platform=$(uname -s | tr '[:upper:]' '[:lower:]')
case "$java_platform" in darwin) java_platform=macos ;; linux) ;; *) fail "unsupported Java gate host $java_platform" ;; esac
java_arch=$(uname -m)
case "$java_arch" in amd64|x86_64) java_arch=x86_64 ;; arm64|aarch64) java_arch=aarch64 ;; *) fail "unsupported Java gate architecture $java_arch" ;; esac
java_file=libricemath_fluid_network_capi.so
if [ "$java_platform" = macos ]; then java_file=libricemath_fluid_network_capi.dylib; fi
mkdir -p "target/java/resources/native/$java_platform-$java_arch" target/java/tmp
cp "target/release/$java_file" "target/java/resources/native/$java_platform-$java_arch/"
jar --create --file target/java/ricemath-fluid-network.jar -C target/java/classes . -C target/java/resources .
(
  unset RICEMATH_FLUID_NETWORK_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
  for test in CoverageTest ReplayTest ErrorThreadTest PropagateTest ControlsInpTest; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/tmp" -cp target/java/ricemath-fluid-network.jar:target/java/tests "$test"
  done
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/tmp" -cp target/java/ricemath-fluid-network.jar:target/java/tests ErrorThreadTest packed
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/java/ricemath-fluid-network.jar:target/java/tests ErrorThreadTest missing-platform
)
test -z "$(find target/java/tmp -mindepth 1 -print -quit)" || fail "Java extracted library was not cleaned up"

step "C#: dotnet build (no package source), dotnet format, tests over the C library"
python3 -I -c 'import shutil; shutil.rmtree("target/csharp", ignore_errors=True)'
dotnet build csharp/tests/RiceMath.FluidNetwork.Tests.csproj -c Release --configfile csharp/nuget.config -warnaserror
dotnet format csharp/tests/RiceMath.FluidNetwork.Tests.csproj --verify-no-changes --no-restore
RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" dotnet target/csharp/RiceMath.FluidNetwork.Tests/bin/Release/net10.0/RiceMath.FluidNetwork.Tests.dll

step "C#: csharp/pack.sh: pack, check the package, replay from the local package folder only"
bash csharp/pack.sh


perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; exit 1; }
  if printf '%s\n' "$pod_out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$pod_out"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '##[[:space:]]*no critic \([A-Za-z0-9_:]+\) -- .+'; then
  echo "a no critic line lacks a named policy and a reason"
  exit 1
fi
for f in $(perl_files); do
  perlcritic --profile perl/.perlcriticrc "$f"
done

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-network-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" RICEMATH_FLUID_NETWORK_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t


step "Perl: standalone CPAN tarball outside the repository"
perl_native="$PWD/target/release/libricemath_fluid_network_capi.so"
perl_dist_tmp=$(mktemp -d)
perl_unpack_tmp=$(mktemp -d)
cp -R perl/. "$perl_dist_tmp/"
(cd "$perl_dist_tmp" && perl Makefile.PL && make -j 2 distcheck && make -j 2 dist)
tar -xzf "$perl_dist_tmp/Math-RiceMath-FluidNetwork-v0.1.2.tar.gz" -C "$perl_unpack_tmp"
(cd "$perl_unpack_tmp/Math-RiceMath-FluidNetwork-v0.1.2" &&
  unset RICEMATH_FLUID_NETWORK_RESULTS &&
  export RICEMATH_FLUIDNETWORK_LIB="$perl_native" &&
  perl Makefile.PL && make -j 2 test)

matlab_start=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);'; then
  echo "MATLAB lint exception lacks a reason"; exit 1
fi
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $M_WARN $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$M_SYS" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-fluid-network-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_network_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidnetwork_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_NETWORK_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB steps: %s seconds\n' "$((SECONDS - matlab_start))"
excel_start=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "No step: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
if grep -rnE --include='*.ts' --include='*.mjs' 'eslint-disable' excel | grep -vE '^[^:]+:[0-9]+:[[:space:]]*// eslint-disable-next-line [@a-zA-Z0-9_/-]+(, [@a-zA-Z0-9_/-]+)* -- [^[:space:]].*$'; then
  echo "Excel lint exception lacks a named rule and a reason"; exit 1
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "No step: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_FLUID_NETWORK_WASM="$PWD/target/wasm/ricemath_fluid_network_wasm.wasm" RICEMATH_FLUID_NETWORK_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "No step: excel/tools/addin.mjs is not present"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - excel_start))"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_start=$SECONDS
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-network-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
native_output=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-network-capi --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$native_output"; exit 1; }
NATIVE=$(printf '%s\n' "$native_output" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
xll_lib="target/$XLL_TARGET/release/libricemath_fluid_network_capi.a"
# Thread-local storage uses libgcc; keep its runtime inside both Windows binaries.
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$xll_lib" $NATIVE -o target/xll/ricemath_fluidnetwork.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$xll_lib" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
xll_include=$("$XLL_CC" -print-sysroot)/mingw/include
if [ ! -d "$xll_include" ]; then xll_include=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$xll_include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-fluid-network-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidnetwork.xll target/xll/fixture_results.tsv tests/fixtures tests/data/uncertain_reference.tsv tests/data/eps_curve.tsv
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, footer and banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
