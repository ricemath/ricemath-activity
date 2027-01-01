import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\s{]+)/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = doc.match(/@customfunction\s+(\w+)/)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const shape = (type) => {
        if (!["number", "number[][]", "R", "Cells"].includes(type))
          fail(`${id}: unsupported type ${type}`);
        return { type: "number", dimensionality: type === "number" ? "scalar" : "matrix" };
      };
      const parameters = match[3]
        .split(",")
        .filter((p) => p.trim())
        .map((parameter) => {
          const [name, type] = parameter.trim().split(/\s*:\s*/);
          const text = doc.match(new RegExp(`@param ${name}([^@]*)`))?.[1].trim();
          if (!text) fail(`${id}: missing @param ${name} text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const text = JSON.stringify(data, null, 2) + "\n";
  if (check) {
    const before = read("excel/generated/functions.json").split("\n");
    const after = text.split("\n");
    const line = Array.from({ length: Math.max(before.length, after.length) }, (_, i) => i).find(
      (i) => before[i] !== after[i],
    );
    if (line !== undefined) {
      const id = after
        .slice(0, line + 1)
        .join("\n")
        .match(/"id": "([^"]+)"/g)
        ?.at(-1);
      fail(`functions.json line ${line + 1} differs (${id ?? "metadata"})`);
    }
  } else {
    mkdirSync(join(root, "excel/generated"), { recursive: true });
    writeFileSync(join(root, "excel/generated/functions.json"), text);
  }
}
// Validate the manifest's XML subset, including balanced tags and quoted attributes.
function xml(text) {
  const stack = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== clean) fail("Malformed XML token");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const tag = token.match(
      /^<(\/)?([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<&]*"|'[^'<&]*'))*\s*)(\/?)>$/,
    );
    if (!tag) fail("Malformed XML tag");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("Mismatched XML tag");
    } else {
      if (!stack.length) roots++;
      const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(attrs).size !== attrs.length) fail("Duplicate XML attribute");
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/generated/functions.json": "excel/generated/functions.json",
  "excel/src/register.js": "excel/src/register.ts",
};
function checkManifest() {
  const text = read("excel/manifest.xml");
  xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(text))
    fail("Invalid manifest GUID");
  if (
    !text.includes('<Namespace resid="Namespace"') ||
    !text.includes('<bt:String id="Namespace" DefaultValue="ACTIVITY"')
  )
    fail("Expected namespace ACTIVITY");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!text.includes(`<Version>${version}</Version>`)) fail("Manifest Version mismatch");
  const resources = [
    ...text.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*\bDefaultValue="([^"]+)"/g),
  ];
  for (const [, resource] of resources) {
    const url = new URL(resource);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      !Object.hasOwn(assets, path) ||
      !existsSync(join(root, assets[path]))
    )
      fail(`Missing manifest resource: ${resource}`);
  }
  if (!resources.length) fail("Missing manifest resources");
  for (const [, id] of text.matchAll(/resid="([^"]+)"/g)) {
    if (!text.includes(`id="${id}"`)) fail(`Missing manifest resource id: ${id}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const destination = resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", destination],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc build failed");
  const copy = (from, to = from) => {
    const target = join(destination, to);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(join(root, from), target);
  };
  for (const path of Object.keys(assets).filter((p) => !p.endsWith(".js"))) copy(path);
  copy("excel/manifest.xml");
  copy("excel/package.json");
  for (const path of ["wasm/js/activity.js", "wasm/js/number-forms.js"]) copy(path);
  if (existsSync(join(root, "target/wasm/activity.wasm")))
    copy("target/wasm/activity.wasm", "excel/src/activity.wasm");
  else console.log("activity.wasm is not built; Excel wasm copy awaits the build");
  for (const path of Object.keys(assets))
    if (!existsSync(join(destination, path))) fail(`Missing built manifest file: ${path}`);
}
try {
  const [command, option] = process.argv.slice(2);
  if (command === "functions-json" && (!option || option === "--check"))
    functionsJson(option === "--check");
  else if (command === "check-manifest" && !option) checkManifest();
  else if (command === "build" && option) build(option);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
