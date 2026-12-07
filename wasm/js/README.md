# @ricemath/fluid-network

JavaScript wrapper of the fluid-network WebAssembly module: heads, flows, losses and levels of a
hydraulic network model. The package holds the module; the wrapper computes nothing.

```sh
npm install @ricemath/fluid-network
```

Node 22 or later:

```js
import { load } from '@ricemath/fluid-network';

// Without an argument, load() reads the .wasm file of the package.
const m = await load();
console.log(m.version);

// One function: the Reynolds number of a flow (test numbers).
const re = m.f64.reynolds(0.1, 0.2, 1e-6);
console.log(re);
```

`load(bytes)` also takes the bytes of the module (or a compiled `WebAssembly.Module`).
The functions, arguments and errors are in
[docs/wasm.md](https://github.com/ricemath/ricemath-fluid-network-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
