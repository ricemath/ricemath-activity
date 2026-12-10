// README check: runs the first "## Example (Node)" block of wasm/js/README.md on the built
// package and compares the output with its comments. Checks section order and links.
// Usage: node --test wasm/tests/readme.mjs (needs target/wasm/activity.wasm, wasm/js/activity.wasm
// or RICEMATH_ACTIVITY_WASM).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const text = readFileSync(join(js, 'README.md'), 'utf8');
const lines = text.split('\n');

const SECTIONS = ['# @ricemath/activity', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** The first js code block after the "## Example (Node)" heading. */
const nodeExample = () => {
  const start = lines.indexOf('## Example (Node)');
  assert.ok(start >= 0, 'section "## Example (Node)" exists');
  const open = lines.findIndex((l, i) => i > start && /^```js\s*$/.test(l));
  assert.ok(open > start, 'a js block follows the Node example heading');
  const close = lines.findIndex((l, i) => i > open && l.startsWith('```'));
  assert.ok(close > open, 'the js block is closed');
  return lines.slice(open + 1, close);
};

test('first Node example runs on the built package and prints the commented output', () => {
  const code = nodeExample();
  const expected = code.filter((l) => l.startsWith('// ')).map((l) => l.slice(3));
  assert.ok(expected.length > 0, 'the example has expected output in comments');
  const wasm = [process.env.RICEMATH_ACTIVITY_WASM, join(js, 'activity.wasm'), join(root, 'target', 'wasm', 'activity.wasm')]
    .find((p) => p && existsSync(p));
  assert.ok(wasm, 'a built activity.wasm exists');
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-activity-readme-'));
  try {
    const pkgDir = join(dir, 'node_modules', '@ricemath', 'activity');
    mkdirSync(pkgDir, { recursive: true });
    for (const f of ['package.json', 'activity.js', 'activity.d.ts']) copyFileSync(join(js, f), join(pkgDir, f));
    copyFileSync(wasm, join(pkgDir, 'activity.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    writeFileSync(join(dir, 'example.mjs'), `${code.join('\n')}\n`);
    const out = execFileSync(process.execPath, ['example.mjs'], { cwd: dir, encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('sections are in the order of the row', () => {
  const found = SECTIONS.map((s) => lines.indexOf(s));
  found.forEach((i, k) => assert.ok(i >= 0, `section ${SECTIONS[k]} exists`));
  assert.deepEqual([...found].sort((a, b) => a - b), found, 'sections are in order');
  assert.ok(text.includes('https://github.com/ricemath/ricemath-activity/blob/HEAD/docs/wasm.md'));
});

test('every link starts with https:// and no line names ricemath-activity-rust', () => {
  lines.forEach((line, i) => {
    assert.equal(line.includes('ricemath-activity-rust'), false, `line ${i + 1} names ricemath-activity-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} must start with https://`);
    }
    for (const m of line.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `line ${i + 1}: link ${m[0]} must start with https://`);
    }
  });
});
