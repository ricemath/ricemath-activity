// Checks the names of wasm/js/activity.d.ts against wasm/js/activity.js.
// Usage: node wasm/tests/check-types.mjs [activity.wasm]   (Node standard library only)
import { readFileSync } from 'node:fs';

const dir = new URL('../js/', import.meta.url);
const read = (name) => readFileSync(new URL(name, dir), 'utf8');
const js = read('activity.js');
const dts = read('activity.d.ts');
const pkg = JSON.parse(read('package.json'));
const names = (text, re) => [...new Set([...text.matchAll(re)].map((x) => x[1]))].sort();
const problems = [];

if (/^export\s*\{/m.test(js) || /^export\s+default/m.test(js)) {
  problems.push('activity.js uses `export {` or `export default`');
}
const written = names(js, /^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+([\w$]+)/gm);
const mod = await import(new URL('activity.js', dir));
const actual = Object.keys(mod).sort();
if (`${written}` !== `${actual}`) problems.push(`exports ${actual} differ from written ${written}`);

const declared = names(dts, /^export\s+(?:declare\s+)?(?:const|function|class)\s+([\w$]+)/gm);
for (const n of actual) if (!declared.includes(n)) problems.push(`${n} has no declaration`);
for (const n of declared) if (!actual.includes(n)) problems.push(`${n} is declared but not exported`);

const body = dts.match(/export interface Functions(?: extends NumberForms)? \{([\s\S]*?)\n\}/);
const generated = read('number-forms.d.ts');
const members = body ? names(body[1] + generated,  /^\s+(\w+)\(/gm) : [];
if (process.argv[2]) {
  const m = await mod.load(readFileSync(process.argv[2]));
  const real = Object.keys(m.f64).filter((k) => k !== 'call').sort();
  if (`${real}` !== `${members}`) problems.push(`Functions ${members} differs from f64 ${real}`);
} else if (members.length === 0) {
  problems.push('interface Functions not found');
}

// The package is published to npm (wasm/build-npm.sh, .github/workflows/npm.yml).
if ('private' in pkg) problems.push('package.json has "private"');
if (pkg.publishConfig?.access !== 'public') problems.push('package.json publishConfig.access is not public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] && Object.keys(pkg[key]).length) problems.push(`package.json has ${key}`);
}

if (problems.length) {
  console.error(`types check: FAILED\n${problems.join('\n')}`);
  process.exit(1);
}
console.log(`types check: ${actual.length} exports, ${members.length} members, package public`);
