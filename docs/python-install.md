# Install pyrmathfluidnetwork

## Install from PyPI

Run this command:

```sh
pip install pyrmathfluidnetwork
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.
The platforms are in [python-wheels.md](python-wheels.md).

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfluidnetwork
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathfluidnetwork
```

## Check the install

Run this code.
It uses a call of the package README.

```python
import pyrmathfluidnetwork as fn

loss, slope = fn.hazen_williams_loss(0.05, 100.0, 0.2, 130.0)
print(f"head loss: {loss:.6f} m")
```

It prints this line:

```text
head loss: 1.283961 m
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install Rust.
   The file `rust-toolchain.toml` names the `stable` channel.
   The wheel workflow uses Rust 1.100.1.
2. Install `maturin` 1.9 or later and before 2.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --offline --locked --release -p ricemath-fluid-network-capi
   ```

4. Copy the C library into the package:

   ```sh
   mkdir -p python/pyrmathfluidnetwork/_lib
   cp target/release/libricemath_fluid_network_capi.so python/pyrmathfluidnetwork/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --offline --locked --compatibility linux --interpreter python3 \
     -o ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathfluidnetwork-*.whl
   ```

The gate also sets `CARGO_TARGET_DIR` for this command.
The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The option `--compatibility linux` gives the wheel a `linux_x86_64` tag on an x86_64 machine.
On macOS, copy `libricemath_fluid_network_capi.dylib`.
On Windows, copy `ricemath_fluid_network_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_FLUID_NETWORK_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_FLUID_NETWORK_LIB` is set, the package tries only that file.
It does not use another file when that file cannot load.
Set it to the path of a library that you built:

```sh
RICEMATH_FLUID_NETWORK_LIB=target/release/libricemath_fluid_network_capi.so \
  PYTHONPATH=python python3 -c "import pyrmathfluidnetwork"
```

## Error when no library is found

When the library does not load, `import pyrmathfluidnetwork` raises `LibraryNotFoundError`.
The message names the value of `RICEMATH_FLUID_NETWORK_LIB`, the installed library and the repository library.
It has this form:

```text
RICEMATH_FLUID_NETWORK_LIB=None; installed library: <path>; repository library: <path>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathfluidnetwork
```
