import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/activity.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm =
  process.env.RICEMATH_ACTIVITY_WASM ??
  new URL("../../target/wasm/activity.wasm", import.meta.url).pathname;
assert.ok(wasm, "RICEMATH_ACTIVITY_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
type Fn = (...args: number[]) => unknown[][];
const u = uncertain as unknown as Record<string, Fn>;
const plain = functions as unknown as Record<string, (...args: number[]) => unknown>;
const close = (a: number, b: number): boolean => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
/** Position of the exact whole-number inputs in the argument list of the plain function. */
const wholes: Record<string, number[]> = {
  dhll_ln_gamma: [1, 2],
  davies_ln_gamma: [1, 2],
  edh_ln_gamma: [2, 3],
  pitzer_ln_gamma: [5, 6, 7, 8],
  pitzer_osmotic_coefficient: [5, 6, 7, 8],
};
function arrange(name: string, reals: number[], ints: number[], std: number): number[] {
  const at = wholes[name] ?? [];
  const length = reals.length + ints.length;
  const plainArgs: number[] = [];
  const spreads: number[] = [];
  for (let i = 0, r = 0, w = 0; i < length; i++) {
    if (at.includes(i)) plainArgs.push(ints[w++] ?? NaN);
    else {
      plainArgs.push(reals[r++] ?? NaN);
      spreads.push(std);
    }
  }
  return [...plainArgs, ...spreads];
}
await test("Given the reference table, when the _U functions run, then value and std_dev agree", async (): Promise<void> => {
  const lines = (await readFile(table, "utf8")).split("\n").filter((l) => l && !l.startsWith("#"));
  let checked = 0;
  for (const line of lines) {
    const [name = "", out = "0", ints = "", point = "", value = "", gradient = ""] =
      line.split("\t");
    const reals = point.split(",").map(Number);
    const wholeValues = ints ? ints.split(",").map(Number) : [];
    const grad = gradient.split(",").map(Number);
    for (const std of [0.01, 0]) {
      const args = arrange(name, reals, wholeValues, std);
      const rows = u[`${name}_u`]?.(...args);
      const row = rows?.[Number(out)] as [number, number, string];
      assert.ok(close(row[0], Number(value)), `${name}: value`);
      const expected = std === 0 ? 0 : Math.sqrt(grad.reduce((s, g) => s + (g * std) ** 2, 0));
      assert.ok(
        close(row[1], expected),
        `${name}: std_dev ${String(row[1])} != ${String(expected)}`,
      );
      assert.equal(row[2], "");
      const count = reals.length + wholeValues.length;
      const plainValue = plain[name]?.(...args.slice(0, count));
      const first = Array.isArray(plainValue)
        ? (plainValue[Number(out)] as number[])[0]
        : plainValue;
      assert.ok(Object.is(row[0], first), `${name}: value bits differ from the plain call`);
      checked += 1;
    }
  }
  assert.ok(checked >= 74);
});
await test("Given empty or bad std_dev cells, when called, then empty counts as 0 and bad is refused", (): void => {
  const empty = uncertain.margules_gibbs_excess_u(
    1.3,
    0.7,
    0.35,
    0,
    0,
    undefined as unknown as number,
  );
  assert.equal((empty[0] as number[])[1], 0);
  setErrorFactory((code, message) => new Error(`${code}: ${message}`));
  assert.throws(() => uncertain.margules_gibbs_excess_u(1.3, 0.7, 0.35, 0, 0, -1), /std_dev/);
});
await test("Given a nominal point near a limit, when called, then the note holds the warning", (): void => {
  const rows = uncertain.margules_gibbs_excess_u(1.3, 0.7, 0.99, 0, 0, 0.01);
  const row = rows[0] as [number, number, string];
  assert.ok(Number.isFinite(row[0]));
  assert.match(row[2], /near_limit: x1/);
});
