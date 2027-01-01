// README check: runs every js example of wasm/js/README.md on the built package and compares its
// output with the text block after it. Checks the section order, one section for each function
// of the type declarations, and the links.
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

const SECTIONS = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes'];
const PARTS = ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**'];

/** All fenced blocks as { lang, body, before } where `before` is the line before the fence. */
const blocks = () => {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    const open = /^```(\w*)\s*$/.exec(lines[i]);
    if (!open) continue;
    const close = lines.findIndex((l, k) => k > i && l.startsWith('```'));
    assert.ok(close > i, `block at line ${i + 1} is closed`);
    out.push({ lang: open[1], body: lines.slice(i + 1, close).join('\n'), before: lines[i - 1] ?? '', line: i + 1 });
    i = close;
  }
  return out;
};

test('every js example runs on the built package and prints the text block after it', () => {
  const all = blocks();
  const shared = all.find((b) => b.before === '<!-- shared data of the examples -->' && b.lang === 'js');
  assert.ok(shared, 'the shared block exists');
  const pairs = [];
  all.forEach((b, i) => {
    const next = all[i + 1];
    if (b.lang === 'js' && b !== shared && next?.lang === 'text') pairs.push([b, next]);
  });
  assert.ok(pairs.length >= 31, `at least 31 examples, found ${pairs.length}`);
  const wasm = [process.env.RICEMATH_ACTIVITY_WASM, join(js, 'activity.wasm'), join(root, 'target', 'wasm', 'activity.wasm')]
    .find((p) => p && existsSync(p));
  assert.ok(wasm, 'a built activity.wasm exists');
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-activity-readme-'));
  try {
    const pkgDir = join(dir, 'node_modules', '@ricemath', 'activity');
    mkdirSync(pkgDir, { recursive: true });
    for (const f of ['package.json', 'activity.js', 'activity.d.ts', 'number-forms.js', 'number-forms.d.ts']) copyFileSync(join(js, f), join(pkgDir, f));
    copyFileSync(wasm, join(pkgDir, 'activity.wasm'));
    writeFileSync(join(dir, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    for (const [code, expected] of pairs) {
      const program = code.body.includes('import ') ? code.body : `${shared.body}\n${code.body}`;
      writeFileSync(join(dir, 'example.mjs'), `${program}\n`);
      const out = execFileSync(process.execPath, ['example.mjs'], { cwd: dir, encoding: 'utf8' });
      assert.equal(out.trimEnd(), expected.body, `example at line ${code.line}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('sections are in the order of the row and the title names the language', () => {
  assert.equal(lines[0], '# @ricemath/activity, for JavaScript and TypeScript');
  assert.ok(lines[2].startsWith('**Languages:**'));
  const found = SECTIONS.map((s) => lines.indexOf(s));
  found.forEach((i, k) => assert.ok(i >= 0, `section ${SECTIONS[k]} exists`));
  assert.deepEqual([...found].sort((a, b) => a - b), found, 'sections are in order');
  assert.ok(lines.includes('<!-- user-page -->'));
});

test('every function of the type declarations has a section with all parts', () => {
  const dts = readFileSync(join(js, 'activity.d.ts'), 'utf8');
  const iface = dts.slice(dts.indexOf('export interface Functions'), dts.indexOf('export interface Precision'));
  const names = [...new Set([...iface.matchAll(/^\s+(\w+)\(args/gm)].map((m) => m[1]))];
  assert.equal(names.length, 47);
  for (const name of names) {
    const start = lines.indexOf(`### \`${name}\``);
    assert.ok(start >= 0, `section of ${name}`);
    const end = lines.findIndex((l, i) => i > start && /^#{2,3} /.test(l));
    const body = lines.slice(start, end).join('\n');
    for (const part of PARTS) assert.ok(body.includes(part), `${name} has ${part}`);
    assert.ok(body.includes('| Name | Type | Unit | Meaning | Limits |'), `${name} has an inputs table`);
  }
});

test('every link starts with https:// or # and no line names the Rust package page', () => {
  lines.forEach((line, i) => {
    assert.equal(line.includes('ricemath-activity-rust'), false, `line ${i + 1} names ricemath-activity-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} must start with https:// or #`);
    }
  });
});
