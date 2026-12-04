import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile, readdir } from "node:fs/promises";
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
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.NO_VALUE,
    STATUS.NOT_CONVERGED,
    STATUS.NULL_POINTER,
    STATUS.PANIC,
    STATUS.UNKNOWN_ERROR,
    STATUS.BAD_CALL,
    769,
  ]) {
    const kind = status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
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
  assert.throws(
    () => functions.margules_ln_gamma(Number.MAX_VALUE, -Number.MAX_VALUE, 0.5),
    /#NUM!/,
  );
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

await test("Given missing tools, when Excel gate runs, then it skips and preserves files", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const section = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));
  const directory = new URL("../", import.meta.url);
  const names = await readdir(directory, { recursive: true });
  const files = await readdir(directory, { recursive: true, withFileTypes: true });
  const paths = files
    .filter((file): boolean => file.isFile())
    .map((file): string => `${file.parentPath}/${file.name}`);
  const before = await Promise.all(paths.map((file): Promise<Buffer> => readFile(file)));
  const prelude = `set -euo pipefail
step() { :; }
have() { echo "SKIPPED: $1 is not installed"; return 1; }
grep() {
  if [ "$1" = "-rnE" ]; then
    if [ -n "$CANDIDATE" ]; then printf '%s\n' "$CANDIDATE"; else return 1; fi
  else command grep "$@"; fi
}
`;
  for (const comment of ["", "// eslint-" + "disable-next-line rule -- documented reason"]) {
    const result = spawnSync("bash", ["-c", prelude + section], {
      encoding: "utf8",
      env: {
        ...process.env,
        // A file cannot contain tool packages, regardless of the host's installed tools.
        RICEMATH_JS_TOOLS: new URL("../package.json", import.meta.url).pathname,
        CANDIDATE: comment ? `excel/src/example.ts:7:${comment}` : "",
      },
      timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /SKIPPED: tsc/);
    assert.match(result.stdout, /SKIPPED: eslint/);
    assert.match(result.stdout, /GATE GREEN\n$/);
  }
  for (const comment of [
    "// eslint-" + "disable",
    "// eslint-" + "disable-next-line rule",
    "// eslint-" + "disable-next-line -- reason",
    "// eslint-" + "disable-next-line rule --   ",
    "// eslint-" + "disable-next-line rule -- reason // eslint-" + "disable",
    "/* eslint-" + "disable */ // eslint-" + "disable-next-line rule -- reason",
  ]) {
    const result = spawnSync("bash", ["-c", prelude + section], {
      encoding: "utf8",
      env: { ...process.env, CANDIDATE: `excel/src/example.ts:7:${comment}` },
      timeout: 5000,
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /excel\/src\/example.ts:7:/);
  }
  assert.deepEqual(await Promise.all(paths.map((file): Promise<Buffer> => readFile(file))), before);
  assert.deepEqual(await readdir(directory, { recursive: true }), names);
});
