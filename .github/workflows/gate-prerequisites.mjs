import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const setupScript = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
const tools = `c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports golangci-lint
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove
  python3 qemu-aarch64 aarch64-linux-gnu-gcc ruff rustc rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier
  R Rscript gfortran fpm cobc gprbuild gprls gnatformat gnatcheck gnatprove
  javac java javadoc jar dotnet pyright kotlinc php swift pkg-config make
  bash sh nice timeout git find sort sed grep head tail awk cat cmp diff cp mv rm mkdir
  mktemp tar readlink dirname basename uname env cut tee touch ar as ld`.split(/\s+/);

const targets = ["aarch64-unknown-linux-gnu", "thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), "activity-gate-"));
  try { return run(dir); } finally { rmSync(dir, { recursive: true, force: true }); }
}

function prerequisite({ missing, target, rustupFails = false, module, component, packageName, toolchain = false, maturin = false, standalone = false } = {}) {
  return sandbox((dir) => {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    writeFileSync(join(dir, "tools/gate.sh"), gate);
    writeFileSync(join(dir, "Cargo.toml"), 'rust-version = "1.85"\n');
    for (const tool of tools) {
      if ((Array.isArray(missing) ? missing : [missing]).includes(tool)) continue;
      if (["dirname", "sed", "grep"].includes(tool)) {
        symlinkSync(`/usr/bin/${tool}`, join(bin, tool));
        continue;
      }
      let body = "exit 0";
      if (tool === "cargo") body = `case "$*" in
        'fmt --version'|'clippy --version') exit 0;;
        *) echo 'unexpected cargo invocation' >&2; exit 73;;
      esac`;
      if (tool === "cargo" && component) body = `if [ "$*" = '${component} --version' ]; then exit 9; fi\n${body}`;
      if (tool === "rustup") body = `case "$*" in
        'target list --installed') ${rustupFails ? "exit 9" : `printf '%s\\n' ${targets.filter((t) => t !== target).join(" ")}`};;
        'run 1.85 rustc --version') exit ${toolchain ? 9 : 0};;
        *) exit 73;;
      esac`;
      if (tool === "perl" && module?.startsWith("Perl")) body = `case "$*" in *${module.slice(5)}*) exit 9;; esac`;
      if (tool === "python3") body = `case "$*" in
        'import ${module?.slice(7)}'|'-c import ${module?.slice(7)}') exit 9;;
        '-m maturin --version') exit ${maturin || standalone ? 9 : 0};;
      esac`;
      if (tool === "Rscript" && module?.startsWith("R ")) body = `case "$*" in *'library(${module.slice(2)})'*) exit 9;; esac`;
      if (tool === "gprls" && module === "Ada AUnit") body = "exit 9";
      if (tool === "php" && module === "PHP ffi") body = "exit 9";
      if (tool === "node") body = "exit 74";
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    if (standalone) {
      writeFileSync(join(bin, "maturin"), "#!/bin/bash\nexit 0\n");
      chmodSync(join(bin, "maturin"), 0o755);
    }
    const prefix = join(dir, "js");
    for (const name of ["@types/node", "typescript-eslint", "eslint"]) {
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
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) test(`Given missing ${tool}, when gate runs, then it fails before builds`, () => {
  failed(prerequisite({ missing: tool }), tool);
});
for (const target of targets) test(`Given missing ${target}, when gate runs, then it fails`, () => {
  failed(prerequisite({ target }), `Rust target ${target}`);
});
test("Given failing rustup, when gate runs, then it reports the listing failure", () => {
  failed(prerequisite({ rustupFails: true }), "rustup (cannot list installed Rust targets)");
});
for (const module of ["Perl FFI::Platypus", "Perl Test2::V0", "Python pytest", "Python pip", "Python venv", "R testthat", "R codetools", "Ada AUnit", "PHP ffi"]) test(`Given missing ${module}, when gate runs, then it fails`, () => {
  failed(prerequisite({ module }), module === "Ada AUnit" ? "Ada AUnit (aunit.gpr)" : module === "PHP ffi" ? "PHP extension ffi" : `${module.split(" ")[0]} ${module.startsWith("R ") ? "package" : "module"} ${module.split(" ")[1]}`);
});
for (const component of ["fmt", "clippy"]) test(`Given missing ${component}, when gate runs, then it fails`, () => {
  failed(prerequisite({ component }), `cargo ${component}`);
});
for (const packageName of ["@types/node", "typescript-eslint", "eslint"]) test(`Given missing ${packageName}, when gate runs, then it fails`, () => {
  failed(prerequisite({ packageName }), `JavaScript package ${packageName}`);
});
test("Given all prerequisites, when gate runs, then it reaches regression tests before builds", () => {
  const result = prerequisite();
  assert.equal(result.status, 74, result.stdout + result.stderr);
  assert.match(result.stdout, /gate prerequisite regression tests/);
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation|SKIPPED|GATE GREEN/);
});

test("Given several absent tools, when startup checks run, then every missing tool is named", () => {
  const result = prerequisite({ missing: ["gcc", "gprbuild", "cobc"] });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /MISSING TOOL: gcc/);
  assert.match(result.stderr, /MISSING TOOL: gprbuild/);
  assert.match(result.stderr, /MISSING TOOL: cobc/);
});

test("Given an absent minimum Rust toolchain, when startup runs, then it fails", () => {
  failed(prerequisite({ toolchain: true }), "Rust toolchain 1.85");
});

test("Given neither maturin entry point, when startup runs, then it fails", () => {
  failed(prerequisite({ maturin: true }), "maturin");
});

test("Given standalone maturin, when startup runs, then prerequisites pass", () => {
  assert.equal(prerequisite({ standalone: true }).status, 74);
});

for (const [language, tool] of [["kotlin", "kotlinc"], ["php", "php"], ["swift", "swift"], ["vb", "dotnet"]]) {
  test(`Given missing ${tool}, when the ${language} gate runs alone, then it fails`, () => {
    sandbox((dir) => {
      symlinkSync("/usr/bin/dirname", join(dir, "dirname"));
      const result = spawnSync("/bin/bash", [join(root, language, "gate.sh")], {
        encoding: "utf8", timeout: 5000, env: { PATH: dir, HOME: dir },
      });
      failed(result, tool);
    });
  });
}

test("Given missing ruff, when the lint checker collects diagnostics, then it fails", () => {
  sandbox((dir) => {
    const result = spawnSync("/usr/bin/python3", ["-I", "-c", `
import runpy
from pathlib import Path
module = runpy.run_path(${JSON.stringify(join(root, "tools/lint/check_lints.py"))})
module["ruff_pairs"](Path(${JSON.stringify(root)}))
`], {
      encoding: "utf8",
      // Allow cold Python imports on a busy runner; keep the test below one minute.
      timeout: 15000,
      env: { PATH: dir },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /MISSING TOOL: ruff/);
  });
});

test("Given missing Go lint tools, when the lint script runs alone, then it names every tool", () => {
  sandbox((dir) => {
    for (const tool of ["dirname", "mktemp", "cat", "touch", "rm", "grep"]) {
      symlinkSync(`/usr/bin/${tool}`, join(dir, tool));
    }
    const result = spawnSync("/bin/sh", [join(root, "tools/lint.sh"), "go"], {
      encoding: "utf8", timeout: 5000, env: { PATH: dir, HOME: dir },
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    for (const tool of ["gofmt", "go", "golangci-lint", "tee"]) {
      assert.ok((result.stdout + result.stderr).includes(`MISSING TOOL: ${tool}`));
    }
  });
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
  assert.doesNotMatch(gate, /SKIPPED|NOT RUN/);
  for (const name of ["kotlin", "php", "swift", "vb"]) {
    assert.doesNotMatch(readFileSync(join(root, name, "gate.sh"), "utf8"), /SKIPPED/);
  }
  assert.match(gate, /export RICEMATH_REPO_TESTS=1/);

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

// The package list of this repository, as `cargo package --list` gives it: the release files and
// the tracked files under src/, tests/ and examples/.
function repositoryList() {
  const tracked = spawnSync("git", ["-C", root, "ls-files", "--", "src", "tests", "examples"], { encoding: "utf8" });
  assert.equal(tracked.status, 0, tracked.stderr);
  const top = ["Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff"];
  return [...top, ...tracked.stdout.split("\n").filter(Boolean)];
}

function cratePackage(list, exitCode = 0) {
  return sandbox((dir) => {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    writeFileSync(join(dir, "list.txt"), list.map((path) => `${path}\n`).join(""));
    writeFileSync(join(bin, "cargo"), `#!/bin/bash\n[ "$*" = 'package --list --allow-dirty --offline' ] || exit 73\ncat "${join(dir, "list.txt")}"\nexit ${exitCode}\n`);
    chmodSync(join(bin, "cargo"), 0o755);
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.notEqual(start, -1, "crates.io package step must exist");
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${gate.slice(start, end)}`], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { PATH: `${bin}:${dirname(process.execPath)}:/usr/bin:/bin` },
    });
  });
}

test("Given the package list of this repository, when the crates.io step runs, then it passes and prints count and size", () => {
  const list = repositoryList();
  const result = cratePackage(list);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, new RegExp(`^crates\\.io package: ${list.length} files, archive \\d+ bytes$`, "m"));
});

test("Given an extra path tools/gate.sh, when the crates.io step runs, then it fails and names the path", () => {
  const result = cratePackage([...repositoryList(), "tools/gate.sh"]);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: path is not allowed in the package: tools\/gate\.sh/);
});

test("Given a list without LICENSE-MIT, when the crates.io step runs, then it fails", () => {
  const result = cratePackage(repositoryList().filter((path) => path !== "LICENSE-MIT"));
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /required file is not in the package: LICENSE-MIT/);
});

test("Given cargo exits 1, when the crates.io step runs, then it fails", () => {
  const result = cratePackage(repositoryList(), 1);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed with exit 1/);
});

function checkReleaseWorkflow(release) {
  assert.match(release, /^name: release$/m);
  assert.match(release, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.equal((release.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(release, /pull_request|schedule|branches/);
  assert.equal((release.match(/secrets\./g) ?? []).length, 0);
  assert.match(release, /^# Publishes to crates\.io when a v\* tag is pushed\. It uses trusted publishing/m);
  const at = release.indexOf("\n  publish-crate:\n");
  assert.notEqual(at, -1);
  const check = release.slice(release.indexOf("\n  check:\n"), at);
  const publish = release.slice(at);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup|gate-prerequisites/);
  assert.match(check, /run: cargo test --workspace --locked --release/);
  assert.match(check, /run: cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  for (const job of [check, publish]) assert.match(job, /^    runs-on: ubuntu-24\.04$/m);
  assert.match(publish, /id: exists[\s\S]*curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"[\s\S]*found=true[\s\S]*found=false/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
  assert.match(publish, /run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/);
  for (const line of release.split("\n").filter((l) => /^\s*(?:-\s*)?uses\s*:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # (v\S+|stable)$/, line);
  }
  assert.equal(workflow(release).status, 0);
}

test("Given the release workflow, when checked, then a v tag publishes with trusted publishing and no stored secret", () => {
  checkReleaseWorkflow(readFileSync(join(root, ".github/workflows/release.yml"), "utf8"));
});

for (const location of ["secret in job", "stored token in second step"]) test(`Given a release with a ${location}, when checked, then it fails`, () => {
  const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const mutated = location === "secret in job"
    ? release.replace("  publish-crate:\n", '  publish-crate:\n    env:\n      TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')
    : release + "      - run: echo stored\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
  assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
});

test("Given a check job that runs the gate, when checked, then it fails", () => {
  const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const mutated = release.replace("      - run: cargo package --locked", "      - run: nice -n 10 tools/gate.sh\n      - run: cargo package --locked");
  assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
});


test("Given CI workflow, when inspected, then the gate job runs in the shared image with a full checkout", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(ci, /^name: gate$/m);
  assert.match(ci, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(ci, /permissions:\n  contents: read/);
  assert.match(ci, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n/);
  assert.match(ci, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m);
  assert.match(ci, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
  assert.match(ci, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"/);
  assert.match(ci, /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/);
  assert.equal(workflow(ci).status, 0);
});

test("Given CI workflow, when inspected, then no step installs a tool or language", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.doesNotMatch(ci, /dtolnay\/rust-toolchain|setup-node|setup-go|setup-python|rustup |apt-get|npm install|go install|pip install|cargo install/);
});

test("Given the gate job, when the image digest changes to a tag, then the check fails", () => {
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.doesNotMatch(ci.replace(/@sha256:[0-9a-f]{64}/, ":latest"), /@sha256:/);
  assert.throws(() => assert.match(ci.replace(/@sha256:[0-9a-f]{64}/, ":latest"), /@sha256:[0-9a-f]{64}/), assert.AssertionError);
});

// Execute setup with inert stubs for each tool that the setup could run. No network is needed.
function setupCommands(content = setupScript, fetchFails = false, extraLock = null) {
  return sandbox((dir) => {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, ".github/workflows"), { recursive: true });
    writeFileSync(join(dir, ".github/workflows/gate-setup.sh"), content);
    for (const tool of ["sudo", "npm", "pip", "python3", "go", "rustup", "apt-get", "cargo"]) {
      writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s %s\\n' '${tool}' "$*"\n${tool === "cargo" && fetchFails ? "exit 9" : ""}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const locks = spawnSync("git", ["-C", root, "ls-files", "-z", "--", "Cargo.lock", "*/Cargo.lock"], { encoding: "utf8" });
    assert.equal(locks.status, 0, locks.stderr);
    let listing = locks.stdout;
    if (extraLock) listing += `${extraLock}\0`;
    writeFileSync(join(bin, "git"), `#!/bin/bash\nprintf '%s\\0' ${listing.split("\0").filter(Boolean).map((path) => `'${path.replaceAll("'", "'\\''")}'`).join(" ")}\n`);
    chmodSync(join(bin, "git"), 0o755);
    return spawnSync("/bin/bash", [".github/workflows/gate-setup.sh"], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { HOME: dir, PATH: `${bin}:/usr/bin:/bin` },
    });
  });
}

test("Given gate-setup.sh, when it is read, then it installs no tool", () => {
  assert.doesNotMatch(setupScript, /^\s*(?:sudo|apt-get|apt|npm|pip|pip3|python3|go|rustup|maturin|ruff)\b|\bgo install\b|\bnpm install\b|\bpip install\b|\bpython3 -m pip\b/m);
});

test("Given gate-setup.sh, when it runs with stub installers, then only cargo fetch commands run", () => {
  const result = setupCommands();
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  const lines = result.stdout.split("\n").filter(Boolean);
  assert.ok(lines.length > 0);
  for (const line of lines) assert.match(line, /^cargo fetch --locked --manifest-path /, line);
  const locks = spawnSync("git", ["-C", root, "ls-files", "--", "Cargo.lock", "*/Cargo.lock"], { encoding: "utf8" });
  assert.equal(locks.status, 0, locks.stderr);
  for (const lock of locks.stdout.trim().split("\n")) {
    assert.ok(result.stdout.includes(`cargo fetch --locked --manifest-path ${lock.replace(/Cargo.lock$/, "Cargo.toml")}\n`), `setup does not fetch ${lock}`);
  }
});

test("Given another locked package with spaces, when setup runs, then its manifest is fetched", () => {
  const result = setupCommands(setupScript, false, "examples/locked package/Cargo.lock");
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /cargo fetch --locked --manifest-path examples\/locked package\/Cargo.toml/);
});

test("Given a failed locked fetch, when setup runs, then setup fails", () => {
  assert.equal(setupCommands(setupScript, true).status, 9);
});

test("Given a failed lockfile listing, when setup runs, then setup fails before a fetch", () => {
  const result = setupCommands(setupScript.replace(/git ls-files[^|]+/, "false "));
  assert.equal(result.status, 1, result.stderr);
  assert.doesNotMatch(result.stdout, /cargo fetch/);
});
