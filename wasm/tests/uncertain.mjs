// Uncertain calls of the JavaScript wrapper against tests/data/uncertain_reference.tsv.
// Usage: node wasm/tests/uncertain.mjs <activity.wasm> <uncertain_reference.tsv>
import { readFileSync } from 'node:fs';
import { ActivityError, load } from '../js/activity.js';

const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) throw new Error('usage: uncertain.mjs <activity.wasm> <uncertain_reference.tsv>');

const lib = await load(readFileSync(wasmPath));
const names = {
  margules_ln_gamma: ['margulesLnGamma', 'ln_gamma', ['a12', 'a21', 'x1']],
  margules_gibbs_excess: ['margulesGibbsExcess', 'gibbs_excess', ['a12', 'a21', 'x1']],
  margules_ln_gamma_dx: ['margulesLnGammaDx', 'derivatives', ['a12', 'a21', 'x1']],
  margules_stability: ['margulesStability', 'stability', ['a12', 'a21', 'x1']],
  van_laar_ln_gamma: ['vanLaarLnGamma', 'ln_gamma', ['a12', 'a21', 'x1']],
  van_laar_gibbs_excess: ['vanLaarGibbsExcess', 'gibbs_excess', ['a12', 'a21', 'x1']],
  van_laar_ln_gamma_dx: ['vanLaarLnGammaDx', 'derivatives', ['a12', 'a21', 'x1']],
  van_laar_stability: ['vanLaarStability', 'stability', ['a12', 'a21', 'x1']],
  dhll_ln_gamma: ['dhllLnGamma', 'ln_gamma', ['a', '@z_plus', '@z_minus', 'ionic_strength']],
  davies_ln_gamma: ['daviesLnGamma', 'ln_gamma', ['a', '@z_plus', '@z_minus', 'ionic_strength']],
  edh_ln_gamma: ['edhLnGamma', 'ln_gamma', ['a', 'ba', '@z_plus', '@z_minus', 'ionic_strength']],
  pitzer_ln_gamma: ['pitzerLnGamma', 'ln_gamma', ['a_phi', 'beta0', 'beta1', 'c_phi', 'alpha', '@z_m', '@z_x', '@nu_m', '@nu_x', 'molality']],
  pitzer_osmotic_coefficient: ['pitzerOsmoticCoefficient', 'osmotic_coefficient', ['a_phi', 'beta0', 'beta1', 'c_phi', 'alpha', '@z_m', '@z_x', '@nu_m', '@nu_x', 'molality']],
};
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
let checked = 0;
for (const line of readFileSync(tsvPath, 'utf8').split('\n')) {
  if (!line || line.startsWith('#')) continue;
  const [fn, out, ints, point, value, gradient] = line.split('\t');
  const [member, field, order] = names[fn];
  const reals = point.split(',').map(Number);
  const counts = ints ? ints.split(',').map(Number) : [];
  const grad = gradient.split(',').map(Number);
  for (const sd of [0.01, 0]) {
    const args = {};
    let r = 0;
    let c = 0;
    for (const key of order) {
      if (key.startsWith('@')) args[key.slice(1)] = counts[c++];
      else args[key] = { value: reals[r], stdDev: sd }, r += 1;
    }
    const result = lib.f64[member](args);
    const cell = Array.isArray(result[field]) ? result[field][Number(out)] : result[field];
    const plain = { ...args };
    for (const [k, v] of Object.entries(args)) if (typeof v === 'object') plain[k] = v.value;
    const base = lib.f64[member](plain)[field];
    const baseValue = Array.isArray(base) ? base[Number(out)] : base;
    if (Object.is(cell.value, baseValue) === false) throw new Error(`${fn}: value bits differ from the plain call`);
    if (!close(cell.value, Number(value))) throw new Error(`${fn}: value ${cell.value} != ${value}`);
    grad.forEach((g, i) => {
      if (!close(cell.gradient[i], g)) throw new Error(`${fn}: gradient[${i}] ${cell.gradient[i]} != ${g}`);
    });
    const expected = sd === 0 ? 0 : Math.sqrt(grad.reduce((s, g) => s + (g * sd) ** 2, 0));
    if (!close(cell.stdDev, expected)) throw new Error(`${fn}: std_dev ${cell.stdDev} != ${expected}`);
    checked += 1;
  }
}

// An error names std_dev; an Uncertain object gives a clear error; near_limit warns.
const plainArgs = { a12: 1.3, a21: 0.7, x1: 0.35 };
try {
  lib.f64.margulesGibbsExcess({ ...plainArgs, x1: { value: 0.35, stdDev: -1 } });
  throw new Error('negative std_dev must fail');
} catch (e) {
  if (!(e instanceof ActivityError) || !/std_dev/.test(e.message)) throw e;
}
class Uncertain { constructor() { this.value = () => 1; } }
try {
  lib.f64.margulesGibbsExcess({ ...plainArgs, x1: new Uncertain() });
  throw new Error('an Uncertain object must fail');
} catch (e) {
  if (!(e instanceof ActivityError) || !/Uncertain/.test(e.message)) throw e;
}
const warn = console.warn;
let called = 0;
console.warn = () => { called += 1; };
const near = lib.f64.margulesGibbsExcess({ ...plainArgs, x1: { value: 0.99, stdDev: 0.01 } });
console.warn = warn;
if (near.warnings.length !== 1 || !near.warnings[0].includes('x1') || called !== 1) throw new Error('near_limit warning missing');
if (!Number.isFinite(near.gibbs_excess.value)) throw new Error('near_limit must keep the result');
console.log(`uncertain: ${checked} reference checks ok`);
