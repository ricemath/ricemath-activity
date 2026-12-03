// Checks the names of wasm/js/activity.d.ts against wasm/js/activity.js.
// Usage: node wasm/tests/check-types.mjs   (Node standard library only)
import { readFileSync } from 'node:fs';

const dir = new URL('../js/', import.meta.url);
const js = readFileSync(new URL('activity.js', dir), 'utf8');
const dts = readFileSync(new URL('activity.d.ts', dir), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('package.json', dir), 'utf8'));
const problems = [];

// Value exports of activity.js: written as `export const|function|class|async function`.
const written = [...js.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/gm)]
  .map((x) => x[1]);
if (/^export\s*\{/m.test(js) || /^export\s+default/m.test(js)) {
  problems.push('activity.js uses `export {` or `export default`');
}
const actual = Object.keys(await import(new URL('activity.js', dir))).sort();
if (JSON.stringify([...written].sort()) !== JSON.stringify(actual)) {
  problems.push(`exports ${actual} differ from the written exports ${written}`);
}

// Value declarations of activity.d.ts (types and interfaces are not values).
const declared = [...dts.matchAll(/^export\s+(?:declare\s+)?(?:const|function|class)\s+([A-Za-z_$][\w$]*)/gm)]
  .map((x) => x[1]).sort();
for (const n of actual) if (!declared.includes(n)) problems.push(`${n} has no declaration`);
for (const n of declared) if (!actual.includes(n)) problems.push(`${n} is declared but not exported`);

// `Functions` equals the members of `m.f64` (a module is needed to list them: compile-free
// check against the TABLE members of activity.js through the declaration of `Functions`).
const body = dts.match(/export interface Functions \{([\s\S]*?)\n\}/);
const members = body ? [...body[1].matchAll(/^\s+([A-Za-z0-9_]+)\(/gm)].map((x) => x[1]).sort() : [];
const wasmPath = process.argv[2];
if (wasmPath) {
  const { load } = await import(new URL('activity.js', dir));
  const m = await load(readFileSync(wasmPath));
  const real = Object.keys(m.f64).filter((k) => k !== 'call').sort();
  if (JSON.stringify(real) !== JSON.stringify(members)) {
    problems.push(`Functions ${members} differs from Object.keys(f64) ${real}`);
  }
} else if (members.length === 0) {
  problems.push('interface Functions not found');
}

if (pkg.private !== true) problems.push('package.json is not private');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] && Object.keys(pkg[key]).length) problems.push(`package.json has ${key}`);
}

if (problems.length) {
  console.error('types check: FAILED');
  for (const p of problems) console.error(p);
  process.exit(1);
}
console.log(`types check: ${actual.length} exports, ${members.length} members, package private`);
