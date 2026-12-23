import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const source = new URL("../", import.meta.url);
const root = mkdtempSync(join(tmpdir(), "activity-addin-"));
cpSync(source, join(root, "excel"), { recursive: true });
const file = (name: string): string => join(root, "excel", name);
const read = (name: string): string => readFileSync(file(name), "utf8");
function run(...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [file("tools/addin.mjs"), ...args], {
    encoding: "utf8",
    timeout: 10000,
  });
}
await test("Given JSDoc, when checked, then metadata has all 52 functions and range types", (): void => {
  const result = run("functions-json", "--check");
  assert.equal(result.status, 0, result.stderr);
  const metadata = JSON.parse(read("generated/functions.json")) as {
    functions: {
      id: string;
      parameters: { dimensionality: string }[];
      result: { dimensionality: string };
    }[];
  };
  assert.equal(metadata.functions.length, 52);
  assert.deepEqual(
    metadata.functions.map((f) => f.id).sort(),
    [...Object.keys(functions), ...Object.keys(uncertain)]
      .map((f) => f.toUpperCase())
      .sort(),
  );
  assert.equal(
    metadata.functions.find((f) => f.id === "NRTL_LN_GAMMA")?.parameters[0]?.dimensionality,
    "matrix",
  );
  assert.equal(metadata.functions[0]?.result.dimensionality, "matrix");
});
await test("Given changed or empty documentation, when checked, then the function is named", (): void => {
  const original = read("src/functions.ts");
  const metadata = read("generated/functions.json");
  for (const replacement of ["@param a12 Changed text.", "@param a12", "@param a12   "]) {
    writeFileSync(file("src/functions.ts"), original.replace(/@param a12[^\n]*/, replacement));
    const result = run("functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /MARGULES_LN_GAMMA/);
    assert.equal(read("generated/functions.json"), metadata);
  }
  writeFileSync(
    file("src/functions.ts"),
    original.replace("Margules activity logarithms for a binary mixture.", ""),
  );
  assert.match(run("functions-json").stderr, /MARGULES_LN_GAMMA/);
  writeFileSync(file("src/functions.ts"), original);
});
await test("Given invalid manifest resources or XML, when validated, then the check fails", (): void => {
  const original = read("manifest.xml");
  assert.equal(run("check-manifest").status, 0);
  for (const changed of [
    original.replace('DefaultValue="ACTIVITY"', 'DefaultValue="WRONG"'),
    original.replace("/excel/src/functions.html", "/missing.html"),
    original.replace("</OfficeApp>", "</Wrong>"),
    original.replace("0.1.2.0", "0.2.0.0"),
    original + "<",
    original.replace('<Namespace resid="Namespace"', '<Namespace resid="Page.Url"'),
  ]) {
    writeFileSync(file("manifest.xml"), changed);
    const result = run("check-manifest");
    assert.notEqual(result.status, 0, result.stdout);
  }
  writeFileSync(file("manifest.xml"), original);
});
await test("Given registration, when Office becomes ready, then every metadata id is associated", async (): Promise<void> => {
  const ids: string[] = [];
  let ready: (() => Promise<void>) | undefined;
  const originalFetch = globalThis.fetch;
  Object.assign(globalThis, {
    Office: {
      onReady(callback: () => Promise<void>): void {
        ready = callback;
      },
    },
    CustomFunctions: {
      Error,
      ErrorCode: { invalidNumber: "num", notAvailable: "na", invalidValue: "value" },
      associate(id: string): void {
        ids.push(id);
      },
    },
  });
  globalThis.fetch = (): Promise<Response> => Promise.reject(new Error("fetch sentinel"));
  try {
    await import("../src/register.ts");
    assert.ok(ready);
    await assert.rejects(ready(), /fetch sentinel/);
    assert.equal(ids.length, 0);
    const wasm = process.env.RICEMATH_ACTIVITY_WASM;
    if (wasm) {
      globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response(readFileSync(wasm)));
      await ready();
      const metadata = JSON.parse(read("generated/functions.json")) as {
        functions: { id: string }[];
      };
      assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
      assert.throws(() => functions.margules_ln_gamma(1, 2, -1), /num/);
    }
  } finally {
    globalThis.fetch = originalFetch;
  }
  const register = read("src/register.ts");
  const entries = [
    ...register.matchAll(/^  ([A-Z][A-Z_]+): (?:functions|uncertain)\.([a-z_]+),/gm),
  ];
  const metadata = JSON.parse(read("generated/functions.json")) as { functions: { id: string }[] };
  assert.deepEqual(
    entries.map((entry) => entry[1]).sort(),
    metadata.functions.map((f) => f.id).sort(),
  );
  for (const entry of entries) assert.equal(entry[1], entry[2]?.toUpperCase());
});
