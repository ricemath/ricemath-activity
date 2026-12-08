# @ricemath/activity

Liquid activity coefficients and excess Gibbs energy (Wilson, NRTL, UNIQUAC, UNIFAC, regular
solution, Margules, van Laar) as a WebAssembly module with a small JavaScript wrapper. The
wrapper computes nothing: every number comes from the module. Node 22 or later, or a browser.

```sh
npm install @ricemath/activity
```

```js
import { load } from '@ricemath/activity';

// load() with no argument reads the activity.wasm file of the package.
const m = await load();
const { ln_gamma } = m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 0.3 });
console.log(m.version, ln_gamma);
// load(bytes) accepts module bytes or a WebAssembly.Module of your own.
```

All functions, arguments, results and errors: [docs/wasm.md](https://github.com/ricemath/ricemath-activity-rust/blob/HEAD/docs/wasm.md).

Licence: MIT OR Apache-2.0, at your option (LICENSE-MIT, LICENSE-APACHE, NOTICE).
