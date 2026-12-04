import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier".split(" ");
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), "activity-gate-"));
  try { return run(dir); } finally { rmSync(dir, { recursive: true, force: true }); }
}

function prerequisite({ missing, target, rustupFails = false, module, component, packageName } = {}) {
  return sandbox((dir) => {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    writeFileSync(join(dir, "tools/gate.sh"), gate);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const tool of tools) {
      if (tool === missing) continue;
      let body = "exit 0";
      if (tool === "cargo") body = `case "$*" in
        'fmt --version'|'clippy --version') exit 0;;
        *) echo 'unexpected cargo invocation' >&2; exit 73;;
      esac`;
      if (tool === "cargo" && component) body = `if [ "$*" = '${component} --version' ]; then exit 9; fi\n${body}`;
      if (tool === "rustup") body = rustupFails ? "exit 9" : `printf '%s\\n' ${targets.filter((t) => t !== target).join(" ")}`;
      if (tool === "perl" && module?.startsWith("Perl")) body = `case "$*" in *${module.slice(5)}*) exit 9;; esac`;
      if (tool === "python3" && module === "Python pytest") body = "exit 9";
      if (tool === "node") body = "exit 74";
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const prefix = join(dir, "js");
    for (const name of ["@types/node", "typescript-eslint"]) {
      if (name !== packageName) mkdirSync(join(prefix, "node_modules", name), { recursive: true });
    }
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { HOME: dir, PATH: bin, RICEMATH_JS_TOOLS: prefix },
    });
  });
}

function failed(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) test(`Given missing ${tool}, when gate runs, then it fails before builds`, () => {
  failed(prerequisite({ missing: tool }), `required tool ${tool} is not installed`);
});
for (const target of targets) test(`Given missing ${target}, when gate runs, then it fails`, () => {
  failed(prerequisite({ target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
});
test("Given failing rustup, when gate runs, then it reports the listing failure", () => {
  failed(prerequisite({ rustupFails: true }), "cannot list installed Rust targets");
});
for (const module of ["Perl FFI::Platypus", "Perl Test2::V0", "Python pytest"]) test(`Given missing ${module}, when gate runs, then it fails`, () => {
  failed(prerequisite({ module }), `required ${module.startsWith("Perl") ? "Perl" : "Python"} module ${module.split(" ")[1]} is missing`);
});
for (const component of ["fmt", "clippy"]) test(`Given missing ${component}, when gate runs, then it fails`, () => {
  failed(prerequisite({ component }), `required Rust component ${component === "fmt" ? "rustfmt" : "clippy"} is not installed`);
});
for (const packageName of ["@types/node", "typescript-eslint"]) test(`Given missing ${packageName}, when gate runs, then it fails`, () => {
  failed(prerequisite({ packageName }), `required JavaScript package ${packageName} is missing`);
});
test("Given all prerequisites, when gate runs, then it reaches regression tests before builds", () => {
  const result = prerequisite();
  assert.equal(result.status, 74, result.stdout + result.stderr);
  assert.match(result.stdout, /gate prerequisite regression tests/);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation|SKIPPED|GATE GREEN/);
});

function workflow(content) {
  return sandbox((dir) => {
    if (content !== null) {
      mkdirSync(join(dir, ".github/workflows"), { recursive: true });
      writeFileSync(join(dir, ".github/workflows/ci.yml"), content);
    }
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    assert.notEqual(start, -1, "workflow validation step must exist");
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { PATH: dirname(process.execPath) + ":/usr/bin:/bin" },
    });
  });
}
for (const content of [null, "", `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`, `jobs:\n  build:\n    uses: owner/repo/path@${"A".repeat(40)} # v1\n`]) test(`Given pinned or absent workflows (${JSON.stringify(content)}), then validation passes`, () => {
  const result = workflow(content);
  assert.equal(result.status, 0, result.stderr);
});
for (const ref of ["actions/checkout@v4", `actions/checkout@${"a".repeat(40)}`, `actions/checkout@${"a".repeat(39)} # v4`]) test(`Given unpinned uses ${ref}, then validation fails`, () => {
  const result = workflow(`steps:\n  - uses: ${ref}\n`);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /workflow action must be pinned/);
});

test("Given required gate steps, then only repository-file guards can skip checks", () => {
  assert.doesNotMatch(gate, /(?:if |elif |&& )have(?:_go)?\s|\bhave(?:_go)?\(\)|\bxll_ready\b|CGO_ENABLED=0 go test/);
  assert.equal((gate.match(/rustup target list/g) ?? []).length, 1);
  const skips = gate.split("\n").filter((line) => line.includes("SKIPPED:"));
  assert.equal(skips.length, 5);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is missing)/);
  }
});

function releaseFiles(citation, zenodo) {
  return sandbox((dir) => {
    writeFileSync(join(dir, "CITATION.cff"), citation);
    writeFileSync(join(dir, ".zenodo.json"), zenodo);
    const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    assert.notEqual(start, -1, "release validation step must exist");
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { PATH: dirname(process.execPath) + ":/usr/bin:/bin" },
    });
  });
}

test("Given real release files, when release validation runs, then blank owner fields pass", () => {
  const result = releaseFiles(readFileSync(join(root, "CITATION.cff"), "utf8"), readFileSync(join(root, ".zenodo.json"), "utf8"));
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
});

for (const file of ["CITATION.cff", ".zenodo.json"]) test(`Given filled doi in ${file}, when release validation runs, then it fails`, () => {
  let citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  const zenodo = JSON.parse(readFileSync(join(root, ".zenodo.json"), "utf8"));
  if (file === "CITATION.cff") citation += '\ndoi: "10.example/invalid"\n';
  else zenodo.doi = "10.example/invalid";
  const result = releaseFiles(citation, JSON.stringify(zenodo));
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /doi/);
});

for (const field of ["orcid", "date-released"]) test(`Given filled CFF ${field}, when release validation runs, then it fails`, () => {
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8") + `\n  ${field}: "filled"\n`;
  const result = releaseFiles(citation, readFileSync(join(root, ".zenodo.json"), "utf8"));
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, new RegExp(field));
});

test("Given explicitly empty CFF owner fields, when release validation runs, then it passes", () => {
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8") + '\norcid: ""\ndoi: ""\ndate-released: ""\n';
  const result = releaseFiles(citation, readFileSync(join(root, ".zenodo.json"), "utf8"));
  assert.equal(result.status, 0, result.stderr);
});

for (const field of ["title", "license", "publication_date", "orcid"]) test(`Given invalid Zenodo ${field}, when release validation runs, then it fails`, () => {
  const zenodo = JSON.parse(readFileSync(join(root, ".zenodo.json"), "utf8"));
  if (field === "orcid") zenodo.creators.push({ name: "Rice, Kevin J.", orcid: "filled" });
  else zenodo[field] = "filled";
  const result = releaseFiles(readFileSync(join(root, "CITATION.cff"), "utf8"), JSON.stringify(zenodo));
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, new RegExp(field));
});

test("Given malformed Zenodo JSON, when release validation runs, then it fails", () => {
  const result = releaseFiles(readFileSync(join(root, "CITATION.cff"), "utf8"), "{");
  assert.equal(result.status, 1, result.stderr);
});

test("Given CI workflow, when inspected, then push and pull requests run setup, prerequisites and gate with pinned actions", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on: \[push, pull_request\]$/m);
  assert.match(ci, /permissions:\n  contents: read/);
  assert.match(ci, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  assert.match(ci, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
  assert.equal(workflow(ci).status, 0);
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain/);
  assert.match(ci, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(ci, /rustup default 1\.100\.1/);
});
