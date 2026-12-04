import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { ActivityError, load, STATUS } from "../../wasm/js/activity.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws(() => engine(), /engine.*initialized/i);
});
const path = process.env.RICEMATH_ACTIVITY_WASM;
assert.ok(path, "RICEMATH_ACTIVITY_WASM must name the wasm module");
const activity = await load(await readFile(path));
setEngine(activity);

await test("Given binary inputs, when dispatched, then f64 results match bit for bit", (): void => {
  for (const x1 of [0, 1e-30, 0.4, 1]) {
    for (const [a12, a21] of [
      [0, 0],
      [1.2, 2.4],
      [-1.2, -2.4],
    ] as const) {
      const args = { a12, a21, x1 };
      assert.deepEqual(
        functions.margules_ln_gamma(a12, a21, x1),
        activity.f64.margulesLnGamma(args).ln_gamma.map((value: number): number[] => [value]),
      );
      assert.equal(
        functions.margules_gibbs_excess(a12, a21, x1),
        activity.f64.margulesGibbsExcess(args).gibbs_excess,
      );
      assert.deepEqual(
        functions.van_laar_ln_gamma(a12, a21, x1),
        activity.f64.vanLaarLnGamma(args).ln_gamma.map((value: number): number[] => [value]),
      );
      assert.equal(
        functions.van_laar_gibbs_excess(a12, a21, x1),
        activity.f64.vanLaarGibbsExcess(args).gibbs_excess,
      );
    }
  }
});

await test("Given invalid input, when called, then NUM names the input", (): void => {
  assert.throws(() => functions.margules_ln_gamma(1, 2, -1), /#NUM!.*x1/);
  assert.throws(() => functions.van_laar_ln_gamma(1, -2, 0.5), /#NUM!.*a21/);
  assert.throws(() => functions.margules_gibbs_excess(NaN, 2, 0.5), /#NUM!.*a12/);
  assert.throws(() => functions.van_laar_gibbs_excess(1, Infinity, 0.5), /#NUM!.*a21/);
});

await test("Given wrapper errors, when mapped, then NUM or VALUE and details survive", (): void => {
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.NOT_CONVERGED]) {
    const code = status === STATUS.NOT_CONVERGED ? "#VALUE!" : "#NUM!";
    assert.throws(
      () =>
        call((): never => {
          throw new ActivityError(status, "kind", "x1", "reason");
        }),
      (error: unknown): boolean =>
        error instanceof Error &&
        error.message.includes(code) &&
        error.message.includes("x1") &&
        error.message.includes("reason"),
    );
  }
  const original = new Error("unrelated");
  assert.throws(
    () =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory((code: string, message: string): Error => new TypeError(`${code}: ${message}`));
  assert.throws(() => functions.margules_ln_gamma(1, 2, -1), TypeError);
});
