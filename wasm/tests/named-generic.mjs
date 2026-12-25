// Runs the same inputs through the named members and the generic `call`; results and errors must agree.
// Usage: node wasm/tests/named-generic.mjs <activity.wasm> (Node standard library only)
import { readFileSync } from 'node:fs';
import { ActivityError, load } from '../js/activity.js';

const [wasmPath] = process.argv.slice(2);
if (!wasmPath) throw new Error('usage: named-generic.mjs <activity.wasm>');
const started = Date.now();
const m = await load(await WebAssembly.compile(readFileSync(wasmPath)));

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bits = (v) => (typeof v === 'bigint' ? v : ((f64[0] = v), u64[0]));
const flat = (r) => Object.values(r).flatMap((v) => (
  Array.isArray(v) || ArrayBuffer.isView(v) ? Array.from(v, bits) : [bits(v)])).join(',');
const outcome = (fn) => {
  try {
    return `ok:${flat(fn())}`;
  } catch (e) {
    if (!(e instanceof ActivityError)) throw e;
    return `err:${e.status}/${e.code}/${e.input}/${e.reason}`;
  }
};

// [member, call name, named args, slots, expected prefix]
const cases = [
  ['margulesLnGamma', 'margules_ln_gamma', { a12: 0.7, a21: 1.3, x1: 0.3 }, [0.7, 1.3, 0.3], 'ok:'],
  ['margulesLnGamma', 'margules_ln_gamma', { a12: 0.7, a21: 1.3, x1: 2 }, [0.7, 1.3, 2], 'err:'],
  ['margulesLnGamma', 'margules_ln_gamma', { a12: 0.7, a21: 1.3, x1: NaN }, [0.7, 1.3, NaN], 'err:'],
  ['wilsonGibbsExcess', 'wilson_gibbs_excess',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: 310.1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 310.1, 0.3, 0.7], 'ok:'],
  ['wilsonGibbsExcess', 'wilson_gibbs_excess',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: -1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, -1, 0.3, 0.7], 'err:'],
  ['unifacWorkLen', 'unifac_work_len', { n: 2, g: 2 }, [2, 2], 'ok:'],
  ['wilsonLnGammaDt', 'wilson_ln_gamma_dt',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: 310.1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 310.1, 0.3, 0.7], 'ok:'],
  ['wilsonExcessEnthalpy', 'wilson_excess_enthalpy',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: -1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, -1, 0.3, 0.7], 'err:'],
  ['wilsonLnGammaDn', 'wilson_ln_gamma_dn',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: 310.1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 310.1, 0.3, 0.7], 'ok:'],
  ['nrtlLnGammaDt', 'nrtl_ln_gamma_dt',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], alpha: [0, 0.3, 0.3, 0], alpha_dt: [0, 0.0003, 0.0003, 0], t: 310.1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 4, 0, 0.3, 0.3, 0, 4, 0, 0.0003, 0.0003, 0, 310.1, 0.3, 0.7], 'ok:'],
  ['nrtlExcessEnthalpy', 'nrtl_excess_enthalpy',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], alpha: [0, 0.3, 0.3, 0], alpha_dt: [0, 0.0003, 0.0003, 0], t: -1, x: [0.3, 0.7] },
    [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 4, 0, 0.3, 0.3, 0, 4, 0, 0.0003, 0.0003, 0, -1, 0.3, 0.7], 'err:'],
  ['uniquacLnGammaDt', 'uniquac_ln_gamma_dt',
    { r: [1.1, 1.7], q: [0.9, 1.3], n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: 310.1, x: [0.3, 0.7] },
    [2, 1.1, 1.7, 2, 0.9, 1.3, 2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, 310.1, 0.3, 0.7], 'ok:'],
  ['uniquacExcessEnthalpy', 'uniquac_excess_enthalpy',
    { r: [1.1, 1.7], q: [0.9, 1.3], n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: -1, x: [0.3, 0.7] },
    [2, 1.1, 1.7, 2, 0.9, 1.3, 2, 4, 0, 0.7, -0.2, 0, 0, 0, 0, -1, 0.3, 0.7], 'err:'],
  ['unifacLnGammaDt', 'unifac_ln_gamma_dt',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacLnGammaDt', 'unifac_ln_gamma_dt',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
  ['unifacExcessEnthalpy', 'unifac_excess_enthalpy',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacExcessEnthalpy', 'unifac_excess_enthalpy',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
  ['unifacLnGammaDn', 'unifac_ln_gamma_dn',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacLnGammaDn', 'unifac_ln_gamma_dn',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
  ['unifacDortmundLnGammaDt', 'unifac_dortmund_ln_gamma_dt',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacDortmundLnGammaDt', 'unifac_dortmund_ln_gamma_dt',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
  ['unifacDortmundExcessEnthalpy', 'unifac_dortmund_excess_enthalpy',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacDortmundExcessEnthalpy', 'unifac_dortmund_excess_enthalpy',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
  ['unifacDortmundLnGammaDn', 'unifac_dortmund_ln_gamma_dn',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: 330, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, 330, 0.4, 0.6], 'ok:'],
  ['unifacDortmundLnGammaDn', 'unifac_dortmund_ln_gamma_dn',
    { n: 2, m: 2, r: [0.9, 1.1, 1.3], q: [0.85, 1, 1.2], main: [0, 0, 1], nu: [1, 1, 0, 0, 0, 2], psiN: 2, a: [0, -0.3, 0.2, 0], b: [0, -150, -420, 0], e: [], f: [], t: -1, x: [0.4, 0.6] },
    [2, 2, 3, 0.9, 1.1, 1.3, 3, 0.85, 1, 1.2, 3, 0, 0, 1, 6, 1, 1, 0, 0, 0, 2, 2, 4, 0, -0.3, 0.2, 0, 4, 0, -150, -420, 0, 0, 0, -1, 0.4, 0.6], 'err:'],
];
let checked = 0;
for (const type of ['f64', 'f32']) {
  for (const [member, name, named, slots, prefix] of cases) {
    const a = outcome(() => m[type][member](named));
    const b = outcome(() => m[type].call(name, slots));
    const c = outcome(() => m[type].call(name, named));
    if (!a.startsWith(prefix)) throw new Error(`${type}.${member}: expected ${prefix} got ${a}`);
    if (a !== b) throw new Error(`${type}.${member}: named ${a} differs from call(slots) ${b}`);
    if (a !== c) throw new Error(`${type}.${member}: named ${a} differs from call(object) ${c}`);
    checked += 1;
  }
}
// Repeating an error call does not change a later success: the detail does not leak.
const bad = outcome(() => m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 2 }));
const good = outcome(() => m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 0.3 }));
const again = outcome(() => m.f64.margulesLnGamma({ a12: 0.7, a21: 1.3, x1: 2 }));
if (!bad.startsWith('err:') || !good.startsWith('ok:') || bad !== again) throw new Error('detail leaked between calls');

// The wasm version equals the version line of the root Cargo.toml.
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8').match(/^version = "([^"]+)"/m);
if (!cargo || m.version !== cargo[1]) throw new Error(`wasm version ${m.version} differs from Cargo ${cargo?.[1]}`);

const elapsed =Date.now() - started;
if (elapsed > 5000) throw new Error(`named-generic took ${elapsed} ms`);
console.log(`wasm named-generic: ${checked} input pairs agree in results and errors`);
