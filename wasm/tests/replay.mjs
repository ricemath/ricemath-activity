// Replays the `R` lines of the native fixture_results example through the module.
// Usage: node wasm/tests/replay.mjs <activity.wasm> <fixture_results.tsv>
// Only the Node standard library is used. See docs/wasm.md, "Tests and proof of equal bits".
import { readFileSync } from 'node:fs';
import { ActivityError, load } from '../js/activity.js';

const [wasmPath, resultsPath] = process.argv.slice(2);
if (!wasmPath || !resultsPath) {
  console.error('usage: replay.mjs <activity.wasm> <fixture_results.tsv>');
  process.exit(2);
}

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bitsOf = (v) => {
  if (typeof v === 'bigint') return v;
  f64[0] = v;
  return u64[0];
};
const fromHex = (text) => (text === '-' ? [] : text.split(',').map((h) => BigInt(`0x${h}`)));
const toNumber = (bits) => {
  u64[0] = bits;
  return f64[0];
};
const hex = (list) => (list.length ? list.map((b) => b.toString(16).padStart(16, '0')).join(',') : '-');

const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 1 || imports[0].module !== 'env'
  || imports[0].name !== 'rm_activity_host_call' || imports[0].kind !== 'function') {
  console.error(`wasm replay: wrong import list ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

/** Flatten a decoded result to the bits of its slots. */
const flatten = (result) => Object.values(result).flatMap((v) => (
  Array.isArray(v) || ArrayBuffer.isView(v) ? Array.from(v, bitsOf) : [bitsOf(v)]));

/** Status, bits and detail field of one call. */
const run = (type, name, args) => {
  try {
    return { status: 0, bits: flatten(m[type].call(name, args)), detail: '-' };
  } catch (e) {
    if (!(e instanceof ActivityError)) throw e;
    return { status: e.status === 100 ? 100 : e.status & 0xff, bits: [], detail: e.input || '-' };
  }
};

const lines = readFileSync(resultsPath, 'utf8').split('\n').filter((l) => l !== '');
const differences = [];
const seen = new Set();
let rows = 0;
let end = -1;
for (const line of lines) {
  const f = line.split('\t');
  if (line.startsWith('END ')) {
    end = Number(line.slice(4));
    continue;
  }
  if (f[0] !== 'R' || f.length !== 8) {
    differences.push(`bad line ${line.slice(0, 80)}`);
    continue;
  }
  rows += 1;
  const [, type, number, id, argsHex, wantHex, status, detail] = f;
  const name = m.functionNames[Number(number)];
  seen.add(Number(number));
  const got = run(type, name, fromHex(argsHex).map(toNumber));
  const same = got.status === Number(status) && got.detail === detail && hex(got.bits) === wantHex;
  if (!same) {
    differences.push(`${type} ${name} case ${id}: native ${status}/${detail}/${wantHex.slice(0, 50)}`
      + ` wasm ${got.status}/${got.detail}/${hex(got.bits).slice(0, 50)}`);
  }
}
const missing = m.functionNames.filter((_, i) => !seen.has(i));
if (end !== rows) differences.push(`count ${rows} differs from END ${end}`);
if (missing.length) differences.push(`no line for ${missing.join(' ')}`);

// Three named members give the bits of `call` with the same slots.
const table = [2, 4, 0, 0.7, -0.2, 0, 0, 0, 0];
const named = [
  ['f64', 'margulesLnGamma', 'margules_ln_gamma', { a12: 0.7, a21: 1.3, x1: 0.3 }, [0.7, 1.3, 0.3]],
  ['f32', 'wilsonGibbsExcess', 'wilson_gibbs_excess',
    { n: 2, a: [0, 0.7, -0.2, 0], b: [], e: [], f: [], t: 310.1, x: [0.3, 0.7] },
    [...table, 310.1, 0.3, 0.7]],
  ['f64', 'unifacWorkLen', 'unifac_work_len', { n: 2, g: 2 }, [2, 2]],
];
for (const [type, member, name, args, slots] of named) {
  const a = flatten(m[type][member](args));
  const b = run(type, name, slots).bits;
  if (a.length === 0 || hex(a) !== hex(b)) differences.push(`${type}.${member} differs from call`);
}

if (differences.length) {
  console.error(`wasm replay: ${differences.length} differences`);
  for (const d of differences.slice(0, 20)) console.error(d);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
