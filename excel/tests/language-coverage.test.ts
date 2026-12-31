import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (path: string): string =>
  readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");
const coverage = read("docs/language-coverage.md");

await test("Given Ada Dortmund functions, when coverage is read, then all five names resolve to declarations", (): void => {
  const modules = {
    unifac: ["gibbs_excess", "ln_gamma"],
    unifac_derivatives: ["excess_enthalpy", "ln_gamma_dn", "ln_gamma_dt"],
  };
  for (const [module, functions] of Object.entries(modules)) {
    const source = read(`ada/src/ricemath_activity-${module}.ads`);
    for (const name of functions) {
      const ada = `Ricemath_Activity.${module === "unifac" ? "Unifac" : "Unifac_Derivatives"}.Dortmund_${name
        .split("_")
        .map((word) => word[0]?.toUpperCase() + word.slice(1))
        .join("_")}`;
      assert.ok(
        coverage.includes(`| ada | unifac_dortmund_${name} | the name is ${ada} |`),
        ada,
      );
      assert.match(source.toLowerCase(), new RegExp(`function dortmund_${name}\\b`));
    }
  }
});

await test("Given pressure callbacks, when coverage is read, then both worksheet exclusions state the callback limit", (): void => {
  const guide = read("docs/excel.md");
  for (const name of ["bubble_pressure", "dew_pressure"]) {
    assert.match(coverage, new RegExp(`\\| excel \\| ${name} \\| [^\\n]*callback[^\\n]* \\|`));
    assert.ok(guide.includes(name));
  }
  assert.match(guide, /need a callback and have no cell form/);
});

await test("Given private derivative scratch, when coverage is read, then both work-length exclusions explain buffer ownership", (): void => {
  for (const name of ["unifac_dn_work_len", "unifac_dt_work_len"]) {
    assert.match(
      coverage,
      new RegExp(`\\| excel \\| ${name} \\| [^\\n]*scratch internally[^\\n]*work buffer[^\\n]* \\|`),
    );
  }
});
