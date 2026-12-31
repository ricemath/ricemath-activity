// Page check for docs/c-api.md: compiles every c example, runs it and compares its output with
// the text block after it. Checks one section for each C function of the header.
// Usage: node --test capi/tests/page_examples.mjs [LIBRARY.a]
// Needs the static library: cargo build --release -p ricemath-activity-capi
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const text = readFileSync(join(root, 'docs', 'c-api.md'), 'utf8');
const lines = text.split('\n');
const library = process.env.RICEMATH_ACTIVITY_CAPI_LIB ?? join(root, 'target', 'release', 'libricemath_activity_capi.a');
const PARTS = ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**'];
const SECTIONS = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes'];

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

test('every c example compiles, runs and prints the text block after it', () => {
  assert.ok(existsSync(library), `static library ${library} exists`);
  const all = blocks();
  const shared = all.find((b) => b.before === '<!-- shared data of the examples -->' && b.lang === 'c');
  assert.ok(shared, 'the shared block exists');
  const pairs = [];
  all.forEach((b, i) => {
    const next = all[i + 1];
    if (b.lang === 'c' && b !== shared && next?.lang === 'text') pairs.push([b, next]);
  });
  assert.ok(pairs.length >= 30, `at least 30 examples, found ${pairs.length}`);
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-activity-c-page-'));
  try {
    for (const [code, expected] of pairs) {
      const program = code.body.includes('int main')
        ? code.body
        : `${shared.body}\n\nint main(void)\n{\n${code.body.split('\n').map((l) => `    ${l}`).join('\n')}\n    return 0;\n}\n`;
      writeFileSync(join(dir, 'e.c'), `${program}\n`);
      execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-I', join(root, 'capi', 'include'),
        join(dir, 'e.c'), library, '-ldl', '-lpthread', '-lm', '-o', join(dir, 'e')]);
      const out = execFileSync(join(dir, 'e'), { encoding: 'utf8' });
      assert.equal(out.trimEnd(), expected.body, `example at line ${code.line}`);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('sections are in the order of the row', () => {
  assert.equal(lines[0], '# ricemath-activity C library, for C');
  assert.ok(lines[2].startsWith('**Languages:**'));
  const found = SECTIONS.map((s) => lines.indexOf(s));
  found.forEach((i, k) => assert.ok(i >= 0, `section ${SECTIONS[k]} exists`));
  assert.deepEqual([...found].sort((a, b) => a - b), found, 'sections are in order');
  assert.ok(lines.includes('<!-- user-page -->'));
  assert.ok(text.includes('also works in C++'));
});

test('every function of the header has a section with all parts and its declaration', () => {
  const header = readFileSync(join(root, 'capi', 'include', 'ricemath_activity.h'), 'utf8');
  const decls = [...header.matchAll(/^int32_t (rm_activity_[a-z0-9_]+)\(/gm)].map((m) => m[1]).filter((n) => !['_f32', '_ratio', '_i64'].some((suffix) => n.endsWith(suffix)) && n !== 'rm_activity_error_kind');
  assert.equal(decls.length, 49);
  for (const decl of decls) {
    const name = decl.slice('rm_activity_'.length);
    const start = lines.indexOf(`### ${name}`);
    assert.ok(start >= 0, `section of ${name}`);
    const end = lines.findIndex((l, i) => i > start && /^#{2,3} /.test(l));
    const body = lines.slice(start, end).join('\n');
    for (const part of PARTS) assert.ok(body.includes(part), `${name} has ${part}`);
    assert.ok(body.includes(`int32_t ${decl}(`), `${name} shows its declaration`);
    assert.ok(body.includes('| Name | Type | Unit | Meaning | Limits |'), `${name} has an inputs table`);
  }
});

test('every link starts with https:// or # and the old example block stays', () => {
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]} must start with https:// or #`);
    }
  });
  assert.ok(text.includes('<!-- expected output of capi/examples/example.c -->'));
});
