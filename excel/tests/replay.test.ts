import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/activity.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { argumentsFor, bits, fixtureKeys, numbers, rows } from "./lib/fixtures.ts";
const results = process.env.RICEMATH_ACTIVITY_RESULTS;
assert.ok(results, "RICEMATH_ACTIVITY_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_ACTIVITY_WASM;
assert.ok(wasm, "RICEMATH_ACTIVITY_WASM must name the wasm module");
const activity = await load(readFileSync(wasm));
setEngine(activity);
type Binding = (...args: (number | number[][])[]) => number | string | number[][];
const bindings = functions as unknown as Record<string, Binding>;
const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
const names = activity.functionNames.filter((name) => !/^(bubble|dew)_pressure$/.test(name));
function checkBindings(available: Record<string, Binding>): void {
  for (const member of Object.keys(activity.f64).filter(
    (key) => key !== "call" && !/^(bubble|dew)Pressure$/.test(key),
  )) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof available[name], "function", `missing custom function for ${member}`);
    assert.ok(source.includes(`@customfunction ${name.toUpperCase()}\n`), member);
  }
}
await test("Given wrapper members, when inspected, then each non-callback has a custom function", () => {
  checkBindings(bindings);
  const incomplete = { ...bindings };
  delete incomplete.nrtl_ln_gamma;
  assert.throws(() => {
    checkBindings(incomplete);
  }, /missing custom function for nrtlLnGamma/);
});
await test("Given native results, when replayed, then every bound f64 line has equal bits or mapped error", () => {
  assert.deepEqual(numbers("-"), []);
  const all = rows(results);
  const records = all.filter((row) => row[0] === "R");
  assert.equal(Number(all.at(-1)?.[0]?.slice(4)), records.length, "native END count");
  const fixtures = fixtureKeys();
  let replayed = 0;
  let unbound = 0;
  const seen = new Set<string>();
  for (const row of records.filter((record) => record[1] === "f64")) {
    const [, , index, id, args, expected, status] = row;
    assert.equal(row.length, 8);
    const name = activity.functionNames[Number(index)];
    assert.ok(name, `unknown wrapper function index ${String(index)}`);
    assert.ok(id === "0" || fixtures.has(`${name}/${String(id)}`), "fixture provenance");
    const fn = bindings[name];
    if (!fn) {
      unbound++;
      continue;
    }
    seen.add(name);
    const invoke = (): ReturnType<Binding> => fn(...argumentsFor(name, numbers(args ?? "-")));
    if (Number(status) === 0) {
      const value = invoke();
      if (Array.isArray(value))
        assert.ok(
          value.every((column) => column.length === 1),
          `${name} must return a column`,
        );
      const flat = Array.isArray(value) ? value.flat() : [value];
      assert.equal(flat.map(bits).join(",") || "-", expected, `${name} case ${String(id)}`);
    } else {
      assert.throws(invoke, [1, 2].includes(Number(status) & 255) ? /#NUM!/ : /#VALUE!/);
    }
    replayed++;
  }
  assert.deepEqual([...seen].sort(), [...names].sort());
  console.log(
    `Excel replay: ${String(replayed)} f64 lines with equal bits or mapped errors; ${String(unbound)} callback lines unbound`,
  );
});

await test("Given malformed packed ranges, when called, then Excel NUM names the rejected field", () => {
  for (const value of [NaN, Infinity, -1, 0.5, 4294967296]) {
    assert.throws(() => functions.unifac_work_len(value, 1), /#NUM!.*n/);
    assert.throws(() => functions.unifac_work_len(1, value), /#NUM!.*g/);
    assert.throws(() => functions.wilson_ln_gamma([[value, 0, 0, 0, 0]], 300, [[1]]), /#NUM!.*n/);
  }
  assert.throws(() => functions.wilson_ln_gamma([[1, 2, 0]], 300, [[1]]), /#NUM!.*a/);
  assert.throws(() => functions.wilson_ln_gamma([[1, 0, 0, 0, 0, 7]], 300, [[1]]), /#NUM!.*range/);
  assert.equal(functions.unifac_work_len(0, 0), 0);
});
