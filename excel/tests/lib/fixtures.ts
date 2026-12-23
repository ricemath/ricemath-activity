import { readFileSync, readdirSync } from "node:fs";
export function rows(path: string | URL): string[][] {
  return readFileSync(path, "utf8")
    .split(/\r?\n/)
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.split("\t"));
}
const view = new DataView(new ArrayBuffer(8));
export function numbers(hex: string): number[] {
  if (hex === "-") return [];
  return hex.split(",").map((value) => {
    view.setBigUint64(0, BigInt(`0x${value}`));
    return view.getFloat64(0);
  });
}
export function bits(value: number | string): string {
  if (typeof value === "string") return BigInt(value).toString(16).padStart(16, "0");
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
  if (/^(margules|van_laar|dhll|edh|davies|pitzer)_/.test(name) || name === "unifac_work_len")
    return data;
  if (name.startsWith("regular")) return [[list()], [list()], data.shift() ?? NaN, [data]];
  const prefix = name.startsWith("uniquac") ? [[list()], [list()]] : [];
  if (name.startsWith("unifac")) prefix.push(packed(2));
  prefix.push(packed(1));
  if (name.startsWith("nrtl")) prefix.push([list()]);
  if (/^nrtl_(ln_gamma_dt|excess_enthalpy)$/.test(name)) prefix.push([list()]);
  return [...prefix, data.shift() ?? NaN, [data]];
}
export function fixtureKeys(): Set<string> {
  const keys = new Set<string>();
  for (const folder of ["fixtures", "data"]) {
    const base = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const file of readdirSync(base).filter((name) => name.endsWith(".tsv")))
      for (const row of rows(new URL(file, base)).slice(1))
        keys.add(`${row[0] ?? ""}/${row[1] ?? ""}`);
  }
  return keys;
}
