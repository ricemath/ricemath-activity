import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/activity.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { argumentsFor, bits, numbers, rows } from "./lib/fixtures.ts";

const results = process.env.RICEMATH_ACTIVITY_RESULTS;
assert.ok(results, "RICEMATH_ACTIVITY_RESULTS must name native fixture results");
const wasm = process.env.RICEMATH_ACTIVITY_WASM;
assert.ok(wasm, "RICEMATH_ACTIVITY_WASM must name the wasm module");
const activity = await load(readFileSync(wasm));
setEngine(activity);
const bindings = functions as unknown as Record<
  string,
  (...args: (number | number[][])[]) => number | string | number[][]
>;
const names = activity.functionNames.filter((name) => !/^(bubble|dew)_pressure$/.test(name));
await test("Given wrapper members, when inspected, then each non-callback has a custom function", () => {
  for (const member of Object.keys(activity.f64).filter(
    (key) => key !== "call" && !/^(bubble|dew)Pressure$/.test(key),
  )) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
  }
});
await test("Given native results, when replayed, then every bound f64 line has equal bits or mapped error", () => {
  const all = rows(results);
  const records = all.filter((row) => row[0] === "R");
  assert.equal(Number(all.at(-1)?.[0]?.slice(4)), records.length, "native END count");
  let replayed = 0;
  let unbound = 0;
  const seen = new Set<string>();
  for (const row of records.filter((record) => record[1] === "f64")) {
    const [, , index, id, args, expected, status, detail] = row;
    assert.equal(row.length, 8);
    const name = activity.functionNames[Number(index)];
    assert.ok(name);
    const fn = bindings[name];
    if (!fn) {
      unbound++;
      continue;
    }
    seen.add(name);
    const invoke = (): number | string | number[][] =>
      fn(...argumentsFor(name, numbers(args ?? "-")));
    if (Number(status) === 0) {
      const value = invoke();
      const flat = Array.isArray(value) ? value.flat() : [value];
      assert.equal(flat.map(bits).join(",") || "-", expected, `${name} case ${String(id)}`);
    } else {
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown) =>
          error instanceof Error &&
          error.message.includes(code) &&
          (detail === "-" || error.message.includes(detail ?? "-")),
        `${name} case ${String(id)}`,
      );
    }
    replayed++;
  }
  assert.deepEqual([...seen].sort(), [...names].sort());
  console.log(
    `Excel replay: ${String(replayed)} f64 lines with equal bits or mapped errors; ${String(unbound)} callback lines unbound`,
  );
});
await test("Given fixtures and absent fields, when read, then tab rows and dash bits are preserved", () => {
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? NaN), "8000000000000000");
  for (const file of [
    "fixtures/cases.tsv",
    "fixtures/values.tsv",
    "fixtures/values_f32.tsv",
    ...["binary_dx", "nrtl_dn", "regular_dn", "uniquac_dn"].flatMap((name) => [
      `data/${name}.tsv`,
      `data/${name}_f32.tsv`,
    ]),
  ]) {
    const fixture = rows(new URL(`../../tests/${file}`, import.meta.url));
    assert.ok(fixture.length > 1, file);
    assert.ok(
      fixture.every((row) => row.length === fixture[0]?.length),
      file,
    );
  }
});
