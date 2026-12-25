import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const document = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(text: string, language: string): string {
  const start = text.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)\\n```").exec(text.slice(start));
  assert.ok(match?.[1], `${language} example block is missing`);
  return match[1] + "\n";
}
function compareLines(actual: string, expected: string): void {
  const left = actual.split("\n");
  const right = expected.split("\n");
  for (let index = 0; index < Math.max(left.length, right.length); index++) {
    assert.equal(left[index], right[index], `example output line ${String(index + 1)}`);
  }
}

await test("Given the guide, when the wasm example runs, then its output matches every documented line", (): void => {
  const text = readFileSync(document, "utf8");
  const wasm = process.env.RICEMATH_ACTIVITY_WASM;
  assert.ok(wasm, "RICEMATH_ACTIVITY_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareLines(result.stdout, block(text, "text"));
});

await test("Given one changed output line, when compared, then the failure names that line", (): void => {
  const output = block(readFileSync(document, "utf8"), "text");
  const lines = output.split("\n");
  for (let index = 0; index < lines.length - 1; index++) {
    const changed = [...lines];
    changed[index] = `${changed[index] ?? ""} changed`;
    assert.throws(
      (): void => {
        compareLines(output, changed.join("\n"));
      },
      new RegExp(`example output line ${String(index + 1)}\\b`),
    );
  }
});

await test("Given the guide, when source and metadata are read, then the example and every id are documented", (): void => {
  const text = readFileSync(document, "utf8");
  assert.equal(
    block(text, "ts"),
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(text.includes(`\`ACTIVITY.${id}(`), id);
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(text.includes(`## ${title}\n`), title);
  }
  assert.match(text, /owner steps/i);
  assert.doesNotMatch(text, /TODO/);
});

await test("Given the callback functions, when the pages and bindings are read, then both name the missing cell form", (): void => {
  const pages = ["excel.md", "excel-xll.md"].map((name) =>
    readFileSync(new URL(`../../docs/${name}`, import.meta.url), "utf8"),
  );
  for (const text of pages) {
    assert.match(text, /bubble_pressure/);
    assert.match(text, /dew_pressure/);
    assert.match(text, /callback/);
  }
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  assert.doesNotMatch(source, /@customfunction (BUBBLE|DEW)_PRESSURE/);
  const udfs = readFileSync(new URL("../../excel-xll/src/udf_list.h", import.meta.url), "utf8");
  assert.doesNotMatch(udfs, /(bubble|dew)_pressure/);
});
