// Given indexed number forms, the generated members must preserve values and reject lossy inputs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ActivityError } from '../js/activity.js';
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/activity.wasm'));
assert.equal(typeof m.f64.margulesLnGammaRatio, 'function');
assert.throws(() => m.f64.margulesLnGammaRatio({ a12: 2n ** 53n + 1n, a21: 1n, x1: 0n }), ActivityError);
console.log('number forms: conversion edges pass');

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const generatedExamples = JSON.parse(read('./number-form-examples.json'));
const { examples, plain: plainExamples } = generatedExamples;
const source = read('../js/activity.js');
const members = new Map([...source.matchAll(/\['(\w+)', '(\w+)',/g)].map((m) => [m[2], m[1]]));
const index = read('../../docs/number-forms.tsv').trimEnd().split('\n').map((line) => line.split('\t'));
const page = read('../js/README.md');
const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const decode = (hex) => hex === '-' ? [] : hex.split(',').map((v) => { u64[0] = BigInt(`0x${v}`); return f64[0]; });
const records = readFileSync(process.argv[3], 'utf8').split('\n').map((line) => line.split('\t'));
const successful = new Map(records.filter((r) => r[0] === 'R' && r[6] === '0')
  .map((r) => [m.functionNames[Number(r[2])], decode(r[4])]));
const counts = (key) => /^(z_|nu_)/.test(key);
const close = (got, expected) => {
  if (Array.isArray(expected)) expected.forEach((v, i) => close(got[i], v));
  else assert.ok(Math.abs(got - expected) <= 8 * Number.EPSILON * Math.max(1, Math.abs(expected)), `${got} != ${expected}`);
};
let checked = 0;
for (const [, name, , single, , ratio, integer] of index.slice(1)) {
  const member = members.get(name);
  for (const [column, ending] of [[single, 'F32'], [ratio, 'Ratio'], [integer, 'I64']]) {
    if (column === '-') {
      if (member) assert.equal(member + ending in m.f64, false, `${name}: unlisted form`);
      continue;
    }
    if (!member || !(member + ending in m.f64)) {
      const reason = page.split('\n').find((line) => line.startsWith(`| \`${name}\` |`));
      assert.ok(reason && reason.split('|')[2].trim().split(', ').includes(ending),
        `${name}${ending}: missing form or reason for this suffix`);
      continue;
    }
    for (const api of [m.f64, m.f32]) {
      assert.equal(typeof api[member + ending], 'function');
      if (ending === 'F32') {
        const registered = plainExamples[name];
        assert.ok(registered, `${name}: missing registered example`);
        assert.deepEqual(api[member + ending](registered), m.f32[member](registered));
        const slots = successful.get(name);
        assert.ok(slots, `${name}: missing successful f32 fixture example`);
        assert.deepEqual(api[member + ending](slots), m.f32.call(name, slots));
        continue;
      }
      const example = examples[name];
      assert.ok(example, `${name}: missing registered example`);
      const plain = Object.fromEntries(Object.entries(example).map(([key, [n, d]]) => [key, Number(n) / Number(d)]));
      const input = Object.fromEntries(Object.entries(example).map(([key, [n, d]], i) => [key,
        counts(key) ? Number(n) / Number(d) : ending === 'I64' ? (BigInt(n) + BigInt(d) - 1n) / BigInt(d)
          : BigInt(d) === 1n && i % 2 === 0 ? BigInt(n) : { num: BigInt(n), den: BigInt(d) },
      ]));
      const reference = ending === 'I64' ? Object.fromEntries(Object.entries(input).map(([k, v]) => [k, Number(v)])) : plain;
      const expected = m.f64[member](reference);
      const got = api[member + ending](input);
      for (const [key, value] of Object.entries(got)) {
        if (typeof value === 'object' && !Array.isArray(value)) {
          assert.equal(typeof value.num, 'bigint');
          assert.equal(typeof value.den, 'bigint');
          close(Number(value.num) / Number(value.den), expected[key]);
        } else close(value, expected[key]);
      }
      const first = Object.keys(example).find((key) => !counts(key));
      assert.throws(() => api[member + ending]({ ...input, [first]: 1n << 63n }), ActivityError);
      if (ending === 'Ratio') {
        assert.throws(() => api[member + ending]({ ...input, [first]: { num: 1n, den: 0n } }), ActivityError);
        if (ratio !== 'exact') {
          for (const bad of [2n ** 53n + 1n, { num: 2n ** 53n + 1n, den: 1n }]) {
            assert.throws(() => api[member + ending]({ ...input, [first]: bad }), ActivityError);
          }
        }
      }
    }
    checked++;
  }
}
assert.deepEqual(m.f64.margulesGibbsExcessRatio({ a12: 1n, a21: 1n, x1: { num: 1n, den: 2n } }),
  { gibbs_excess: { num: 1n, den: 4n } });
assert.deepEqual(m.f64.margulesGibbsExcessRatio({ a12: 2n ** 53n + 1n, a21: 0n, x1: 0n }),
  { gibbs_excess: { num: 0n, den: 1n } });
assert.deepEqual(m.f64.margulesStabilityRatio({ a12: 1n, a21: 1n, x1: { num: 1n, den: 2n } }),
  { stability: { num: 1n, den: 2n } });
assert.deepEqual(m.f64.margulesGibbsExcessRatio({ a12: -(1n << 63n), a21: 0n, x1: 0n }),
  { gibbs_excess: { num: 0n, den: 1n } });
assert.throws(() => m.f64.margulesGibbsExcessRatio({ a12: -(1n << 63n) - 1n, a21: 0n, x1: 0n }), ActivityError);
assert.throws(() => m.f64.margulesLnGammaF32({ a12: 1e40, a21: 1, x1: 0.5 }), ActivityError);
assert.throws(() => m.f64.dhllLnGammaF32({ a: 3e38, z_plus: 2, z_minus: 2, ionic_strength: 1 }), ActivityError);
assert.equal(m.f64.margulesGibbsExcessF32({ a12: 0.7, a21: 1.3, x1: 0.3 }).gibbs_excess,
  Math.fround(m.f64.margulesGibbsExcess({ a12: Math.fround(0.7), a21: Math.fround(1.3), x1: Math.fround(0.3) }).gibbs_excess));
console.log(`number forms: ${checked} forms, both namespaces, register coverage and conversion edges pass`);
