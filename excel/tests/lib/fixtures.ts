import { readFileSync } from "node:fs";

export function rows(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .split(/\r?\n/)
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split("\t"));
}
export function numbers(hex: string): number[] {
  if (hex === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return hex.split(",").map((value) => {
    view.setBigUint64(0, BigInt(`0x${value}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number | string): string {
  if (typeof value === "string") return BigInt(value).toString(16).padStart(16, "0");
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
// Convert wire slots into Excel scalar arguments and row-by-row ranges.
export function argumentsFor(name: string, slots: number[]): (number | number[][])[] {
  const data = [...slots];
  const list = (): number[] => data.splice(0, data.shift() ?? 0);
  const packed = (headers: number): number[][] => {
    const start = slots.length - data.length;
    data.splice(0, headers);
    for (let i = 0; i < 4; i++) list();
    return [slots.slice(start, slots.length - data.length)];
  };
  if (/^(margules|van_laar)_/.test(name) || name === "unifac_work_len") return data;
  if (name.startsWith("regular")) return [[list()], [list()], data.shift() ?? NaN, [data]];
  const prefix: number[][][] = [];
  if (name.startsWith("uniquac")) prefix.push([list()], [list()]);
  if (name.startsWith("unifac")) prefix.push(packed(2));
  prefix.push(packed(1));
  if (name.startsWith("nrtl")) prefix.push([list()]);
  return [...prefix, data.shift() ?? NaN, [data]];
}

export function fixtureCount(): number {
  let count = 3; // The native generator adds three work-length calls per precision.
  for (const stem of [
    "cases",
    "values",
    "values_f32",
    "binary_dx",
    "binary_dx_f32",
    "nrtl_dn",
    "nrtl_dn_f32",
    "regular_dn",
    "regular_dn_f32",
    "uniquac_dn",
    "uniquac_dn_f32",
  ]) {
    const path = `${stem.startsWith("cases") || stem.startsWith("values") ? "fixtures" : "data"}/${stem}.tsv`;
    const fixture = rows(new URL(`../../../tests/${path}`, import.meta.url)).slice(1);
    if (stem === "cases" || stem.endsWith("f32")) continue;
    count += fixture.filter(
      (row) =>
        !["InvalidInput:work", "InvalidInput:out"].includes(row[5] ?? "") &&
        (stem === "values" || row[4] === "-"),
    ).length;
  }
  return count;
}
