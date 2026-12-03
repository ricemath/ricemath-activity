// Example of docs/wasm.md. Usage: node wasm/js/example.mjs <module.wasm>
import { readFile } from 'node:fs/promises';
import { load, ActivityError } from './activity.js';

const m = await load(await readFile(process.argv[2]));
const mar = { a12: 0.7, a21: 1.3, x1: 0.3 };
const reg = { v: [58, 18], delta: [15, 47], t: 300, x: [0.4, 0.6] };

console.log('version', m.version, 'functions', m.functionNames.length);
console.log('margules ln_gamma f64', m.f64.margulesLnGamma(mar).ln_gamma.join(' '));
console.log('margules ln_gamma f32', m.f32.margulesLnGamma(mar).ln_gamma.join(' '));
console.log('van Laar G^E', m.f64.vanLaarGibbsExcess(mar).gibbs_excess);
console.log('margules stability', m.f64.margulesStability(mar).stability);
console.log('regular ln_gamma', m.f64.regularLnGamma(reg).ln_gamma.join(' '));
console.log('unifac work_len', m.f64.unifacWorkLen({ n: 2, g: 3 }).work_len);
try {
  m.f64.margulesGibbsExcess({ ...mar, x1: -1 });
} catch (e) {
  if (!(e instanceof ActivityError)) throw e;
  console.log('error', e.status, e.code, e.input, e.reason);
}
