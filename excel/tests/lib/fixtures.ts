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
  const table = (): number[][] => [
    [
      data.shift() ?? NaN,
      ...Array.from({ length: 4 }, () => {
        const v = list();
        return [v.length, ...v];
      }).flat(),
    ],
  ];
  if (/^(margules|van_laar)_/.test(name) || name === "unifac_work_len") return data;
  if (name.startsWith("regular")) return [[list()], [list()], data.shift() ?? NaN, [data]];
  const prefix: number[][][] = [];
  if (name.startsWith("uniquac")) prefix.push([list()], [list()]);
  if (name.startsWith("unifac")) {
    const header = data.splice(0, 2);
    prefix.push([
      [
        ...header,
        ...Array.from({ length: 4 }, () => {
          const v = list();
          return [v.length, ...v];
        }).flat(),
      ],
    ]);
  }
  prefix.push(table());
  if (name.startsWith("nrtl")) prefix.push([list()]);
  return [...prefix, data.shift() ?? NaN, [data]];
}
