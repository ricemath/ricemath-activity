import { readFile } from "node:fs/promises";
import { ActivityError, load, STATUS } from "../../wasm/js/activity.js";
import { call, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function row(formula: string, compute: () => number | number[][]): void {
  const result = compute();
  const cells = typeof result === "number" ? [result] : result.flat();
  console.log(
    `${formula} | ${cells.map((value: number): string => value.toPrecision(12)).join(" ; ")}`,
  );
}
function errorRow(label: string, compute: () => unknown): void {
  try {
    compute();
    throw new Error("Expected an Excel error");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
    console.log(`${label} | ${error.message}`);
  }
}

console.log("Formula | Cell values (spilled downward, 12 significant digits)");
row("=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,0.3)", (): number[][] =>
  functions.margules_ln_gamma(0.7, 1.3, 0.3),
);
row("=ACTIVITY.VAN_LAAR_GIBBS_EXCESS(0.7,1.3,0.3)", (): number =>
  functions.van_laar_gibbs_excess(0.7, 1.3, 0.3),
);
row("=ACTIVITY.WILSON_LN_GAMMA({2,4,0,-0.3,0.2,0,0,0,0},350,{0.4;0.6})", (): number[][] =>
  functions.wilson_ln_gamma([[2, 4, 0, -0.3, 0.2, 0, 0, 0, 0]], 350, [[0.4], [0.6]]),
);
row("=ACTIVITY.REGULAR_GIBBS_EXCESS({0.0001;0.00012},{18000;22000},300,{0.4;0.6})", (): number =>
  functions.regular_gibbs_excess([[0.0001], [0.00012]], [[18000], [22000]], 300, [[0.4], [0.6]]),
);
row("=ACTIVITY.UNIQUAC_GIBBS_EXCESS({1;2},{1;1.5},{2,0,0,0,0},300,{0.4;0.6})", (): number =>
  functions.uniquac_gibbs_excess([[1], [2]], [[1], [1.5]], [[2, 0, 0, 0, 0]], 300, [[0.4], [0.6]]),
);
errorRow("=ACTIVITY.MARGULES_LN_GAMMA(0.7,1.3,-1)", (): number[][] =>
  functions.margules_ln_gamma(0.7, 1.3, -1),
);
// Exercise a host protocol failure without corrupting a working engine.
errorRow("Host bad_call (simulated)", (): never =>
  call((): never => {
    throw new ActivityError(STATUS.BAD_CALL, "bad_call", "", "example host failure");
  }),
);
