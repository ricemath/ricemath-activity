import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 qemu-aarch64 aarch64-linux-gnu-gcc ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc eslint prettier R Rscript gfortran fpm".split(" ");
const targets = ["aarch64-unknown-linux-gnu", "thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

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
  assert.equal(skips.length, 12);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is missing|gprbuild"|gnatformat"|gnatcheck"|gnatprove"|AUnit"|cobc")/);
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
  assert.match(release, /^on:\n  push:\n    tags: \["v\*"\]\npermissions:\n  contents: read\njobs:\n/m);
  assert.equal((release.match(/^on:/gm) ?? []).length, 1);
  assert.doesNotMatch(release, /pull_request|workflow_dispatch|schedule|branches/);
  assert.doesNotMatch(release, /id-token|crates-io-auth-action/);
  assert.equal((release.match(/secrets\./g) ?? []).length, 1);
  assert.match(release, /^# Publishes to crates\.io when a v\* tag is pushed\. The workflow publishes nothing for a version\n# that is already on crates\.io\. It uses the CARGO_REGISTRY_TOKEN secret of the ricemath organization\./);
  const at = release.indexOf("\n  publish-crate:\n");
  assert.notEqual(at, -1);
  const check = release.slice(release.indexOf("\n  check:\n"), at);
  const publish = release.slice(at);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read$/m);
  for (const job of [check, publish]) assert.match(job, /^    runs-on: ubuntu-24\.04$/m);
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  for (const line of ci.split("\n").filter((l) => /uses:|with:|node-version|go-version|cache:|rustup|gate-setup|gate-prerequisites|tools\/gate\.sh/.test(l))) {
    assert.ok(check.includes(line), `check job lacks ${line.trim()}`);
  }
  assert.match(check, /v="\$\(grep -m1 '\^version = ' Cargo\.toml \| cut -d'"' -f2\)"\n\s+test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /run: cargo publish --dry-run --locked/);
  assert.match(publish, /id: exists[\s\S]*curl -sf https:\/\/index\.crates\.io\/ri\/ce\/ricemath-activity[\s\S]*found=true[\s\S]*found=false/);
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => /^        run: cargo publish --locked$/m.test(step));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^if: steps\.exists\.outputs\.found == 'false'\n        run: cargo publish --locked\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n$/);
  for (const line of release.split("\n").filter((l) => /^\s*(?:-\s*)?uses\s*:/.test(l))) {
    assert.match(line, /@[0-9a-f]{40} # v\S+$/, line);
  }
  assert.equal(workflow(release).status, 0);
}

test("Given the release workflow, when checked, then a v tag publishes with the organisation token only in the guarded publish step", () => {
  checkReleaseWorkflow(readFileSync(join(root, ".github/workflows/release.yml"), "utf8"));
});

for (const location of ["job", "second step"]) test(`Given the release token at ${location} level, when checked, then it fails`, () => {
  const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const tokenEnv = '        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  assert.ok(release.includes(tokenEnv));
  const misplaced = release.replace(tokenEnv, "");
  const mutated = location === "job"
    ? misplaced.replace("  publish-crate:\n", '  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')
    : misplaced + "      - run: echo misplaced-token\n" + tokenEnv;
  assert.equal((mutated.match(/secrets\./g) ?? []).length, 1);
  assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
});

test("Given a second step with a duplicate release token, when checked, then it fails", () => {
  const release = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");
  const mutated = release + '      - run: echo duplicate-token\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n';
  assert.throws(() => checkReleaseWorkflow(mutated), assert.AssertionError);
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

const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');

// Execute setup with inert installers. No network or installed package is needed.
function setupCommands(content = setup, fetchFails = false, extraLock = null) {
  return sandbox((dir) => {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    mkdirSync(join(dir, '.github/workflows'), { recursive: true });
    writeFileSync(join(dir, '.github/workflows/gate-setup.sh'), content);
    for (const tool of ['sudo', 'npm', 'python3', 'go', 'rustup', 'cargo']) {
      writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s %s\\n' '${tool}' "$*"\n${tool === 'cargo' && fetchFails ? 'exit 9' : ''}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const locks = spawnSync('git', ['-C', root, 'ls-files', '-z', '--', 'Cargo.lock', '*/Cargo.lock'], { encoding: 'utf8' });
    assert.equal(locks.status, 0, locks.stderr);
    if (extraLock) locks.stdout += `${extraLock}\0`;
    // Emit the tracked paths as NUL-delimited records.
    writeFileSync(join(bin, 'git'), `#!/bin/bash\nprintf '%s\\0' ${locks.stdout.split('\0').filter(Boolean).map((path) => `'${path.replaceAll("'", "'\\''")}'`).join(' ')}\n`);
    chmodSync(join(bin, 'git'), 0o755);
    return spawnSync('/bin/bash', ['.github/workflows/gate-setup.sh'], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
      env: { HOME: dir, PATH: `${bin}:/usr/bin:/bin` },
    });
  });
}

function checkSetup(content = setup) {
  const result = setupCommands(content);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  const commands = result.stdout;
  const requireInstall = (name, pattern) => assert.match(commands, pattern, `setup does not install ${name}`);
  // These commands come with ubuntu-24.04. Other commands have explicit providers below.
  const image = new Set('bash git nice awk basename cat chmod cmp cp cut diff dirname echo find grep head mkdir mktemp readlink sed sort tar test timeout printf'.split(' '));
  const providers = {
    'c++': 'build-essential', cc: 'build-essential', gfortran: 'gfortran', 'g++': 'build-essential', gcc: 'build-essential',
    'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', nm: 'binutils',
    mkoctfile: 'octave-dev', octave: 'octave', perl: 'perl', podchecker: 'perl', prove: 'perl',
    perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', wine: 'wine', R: 'r-base-core', Rscript: 'r-base-core',
    'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', 'qemu-aarch64': 'qemu-user', 'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', python3: 'python3-dev',
  };
  const pinned = {
    ruff: 'ruff==0.17.6', mh_lint: 'miss_hit==0.9.44', mh_metric: 'miss_hit==0.9.44', mh_style: 'miss_hit==0.9.44',
    maturin: 'maturin==1.16.0', fpm: 'fpm==0.14.0', pytest: 'pytest==9.2.0',
    tsc: 'typescript@5.9.3', eslint: 'eslint@9.39.1', prettier: 'prettier@3.6.2',
    'typescript-eslint': 'typescript-eslint@8.46.2', '@types/node': '@types/node@22.15.30',
    gofumpt: 'mvdan.cc/gofumpt@v0.8.0', goimports: 'golang.org/x/tools/cmd/goimports@v0.31.0',
    staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
    'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
  };
  for (const [name, pkg] of Object.entries(providers)) {
    const apt = commands.split('\n').find((line) => line.startsWith('sudo apt-get install ')) ?? '';
    assert.ok(apt.split(/\s+/).includes(pkg), `setup does not install ${name} (${pkg})`);
  }
  for (const [name, pkg] of Object.entries(pinned)) assert.ok(commands.split(/\s+/).includes(pkg), `setup does not install ${name} (${pkg})`);
  for (const pkg of ['libffi-platypus-perl', 'libtest2-suite-perl', 'python3-pip', 'python3-venv']) {
    assert.ok(commands.split(/\s+/).includes(pkg), `setup does not install ${pkg}`);
  }
  for (const target of targets) requireInstall(target, new RegExp(`rustup target add [^\\n]*\\b${target}\\b`));
  const ci = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(ci, /node-version: '22\.22\.1'/);
  assert.match(ci, /RUSTUP_TOOLCHAIN: 1\.100\.1/);
  assert.match(ci, /go-version: '1\.26\.11'/);
  assert.match(ci, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  for (const tool of tools) assert.ok(image.has(tool) || tool in providers || tool in pinned || ['cargo', 'rustup', 'node', 'go'].includes(tool), `unmapped gate tool ${tool}`);
  const required = gate.match(/for tool in ([\s\S]*?); do\n  require_tool/)[1].replaceAll('\\', '').split(/\s+/).filter(Boolean);
  for (const tool of required) assert.ok(tools.includes(tool), `unmapped gate tool ${tool}`);
  for (const match of gate.matchAll(/python3 -m ([a-z_]+)/g)) {
    assert.ok(match[1] in pinned || match[1] === 'venv', `unmapped Python module ${match[1]}`);
  }
  for (const match of gate.matchAll(/perl -M([^ ]+)/g)) {
    assert.ok(['FFI::Platypus', 'Test2::V0'].includes(match[1]), `unmapped Perl module ${match[1]}`);
  }
  const requiredTargets = gate.match(/for target in ([^;]+); do/)[1].split(/\s+/);
  for (const target of requiredTargets) assert.ok(targets.includes(target), `unmapped Rust target ${target}`);
  const locks = spawnSync('git', ['-C', root, 'ls-files', '--', 'Cargo.lock', '*/Cargo.lock'], { encoding: 'utf8' });
  assert.equal(locks.status, 0, locks.stderr);
  for (const lock of locks.stdout.trim().split('\n')) {
    assert.ok(commands.includes(`cargo fetch --locked --manifest-path ${lock.replace(/Cargo.lock$/, 'Cargo.toml')}\n`), `setup does not fetch ${lock}`);
  }
  return commands;
}

test('Given all gate dependencies, when setup runs, then every provider and lockfile is prepared', () => {
  checkSetup();
});
for (const name of ['maturin', 'ruff', 'typescript', 'miss_hit', 'gofumpt', 'libffi-platypus-perl', 'python3-venv']) {
  test(`Given removed ${name}, when setup is checked, then it fails and names the tool`, () => {
    assert.throws(() => checkSetup(setup.replaceAll(name, 'removed-provider')), new RegExp(name === 'miss_hit' ? 'mh_lint' : name === 'typescript' ? 'tsc' : name));
  });
}
test('Given a failed locked fetch, when setup runs, then setup fails', () => {
  assert.equal(setupCommands(setup, true).status, 9);
});

for (const [name, pattern] of [
  ['locked fetch', /cargo fetch --locked[^\n]*/g],
  ['wasm32-unknown-unknown', /wasm32-unknown-unknown/g],
  ['typescript-eslint', /typescript-eslint@[^\s]+/g],
  ['@types/node', /@types\/node@[^\s]+/g],
]) test(`Given removed ${name}, when setup is checked, then it fails and names the dependency`, () => {
  assert.throws(() => checkSetup(setup.replace(pattern, 'true')), new RegExp(name === 'locked fetch' ? 'Cargo.lock' : name));
});

test('Given another locked package with spaces, when setup runs, then its manifest is fetched', () => {
  const result = setupCommands(setup, false, 'examples/locked package/Cargo.lock');
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /cargo fetch --locked --manifest-path examples\/locked package\/Cargo.toml/);
});

test('Given a failed lockfile listing, when setup runs, then setup fails before a fetch', () => {
  const result = setupCommands(setup.replace(/git ls-files[^|]+/, 'false '));
  assert.equal(result.status, 1, result.stderr);
  assert.doesNotMatch(result.stdout, /cargo fetch/);
});
