import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf("# All Ada products");
const end = gate.indexOf('step "WebAssembly:', start);
assert.ok(start >= 0 && end > start);
const block = gate.slice(start, end);

test("Given no gprbuild, when Ada steps run, then all five skip", () => {
  const path = mkdtempSync(join(tmpdir(), "activity-ada-gate-"));
  for (const tool of ["mkdir", "find", "sort"]) {
    symlinkSync(`/usr/bin/${tool}`, join(path, tool));
  }
  const result = spawnSync("/bin/bash", ["-c",
    `set -eu; step() { :; }; ${block}
echo 'GATE GREEN'`], {
    env: { ...process.env, PATH: path }, encoding: "utf8", timeout: 10000,
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, "SKIPPED: gprbuild\n".repeat(5) + "GATE GREEN\n");
});

test("Given strict Ada settings, when the gate runs, then checks are active", () => {
  const project = readFileSync("ada/ricemath_activity.gpr", "utf8");
  for (const flag of ["-gnat2022", "-gnatwa", "-gnatwe", "-gnata", "-gnatVa",
    "-gnatVF", "-gnaty", "-ffp-contract=off", "-O1"]) {
    assert.ok(project.includes(`"${flag}"`), flag);
  }
  assert.ok(block.includes("--checks-as-errors=on"));
  assert.ok(block.includes("--mode=silver"));
  assert.ok(block.includes("--level=2"));
  assert.ok(block.includes('ACTIVITY_ADA_BUILD="$PWD/target/ada"'));
});
