// npm package check: packs wasm/js, installs the tarball in a temporary folder, imports
// @ricemath/activity from there and compares one value with the recorded fixture results.
// Usage: node --test wasm/tests/package.mjs (run wasm/build-npm.sh first; it runs it when the
// .wasm file is missing). RICEMATH_ACTIVITY_RESULTS names a fixture_results.tsv to reuse.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm', 'js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bitsOf = (v) => ((f64[0] = v), u64[0]);
const toNumber = (bits) => ((u64[0] = bits), f64[0]);
const fromHex = (text) => (text === '-' ? [] : text.split(',').map((h) => BigInt(`0x${h}`)));

/** Recorded results: the gate's copy, or the fixture_results example of the wasm crate. */
const fixtureResults = () => {
  const given = process.env.RICEMATH_ACTIVITY_RESULTS;
  if (given) return readFileSync(given, 'utf8');
  const home = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
  const onPath = (process.env.PATH ?? '').split(delimiter).some((d) => existsSync(join(d, 'cargo')));
  return execFileSync(onPath ? 'cargo' : join(home, 'bin', 'cargo'), ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-activity-wasm',
    '--example', 'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
};

test('package.json is publishable and matches the crate version', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const version = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(pkg.version, version);
  assert.equal('private' in pkg, false);
  assert.equal(pkg.name, '@ricemath/activity');
  for (const f of ['activity.js', 'activity.d.ts', 'activity.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
});

test('package.json repository, homepage, bugs, keywords and version name the repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository = "([^"]+)"/m.exec(cargo)?.[1];
  const version = /^version = "([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repository, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'field repository.directory must be "wasm/js"');
  assert.ok(typeof pkg.homepage === 'string' && pkg.homepage.startsWith(repository), 'field homepage must start with the Cargo.toml repository');
  assert.ok(typeof pkg.bugs?.url === 'string' && pkg.bugs.url.startsWith(repository), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.equal(pkg.version, version, 'field version must equal the root Cargo.toml version');
});

test('npm pack tarball installs; load() with and without bytes gives the recorded bits', async () => {
  if (!existsSync(join(js, 'activity.wasm'))) {
    execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { stdio: 'inherit' });
  }
  for (const f of ['activity.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(js, f)), `wasm/build-npm.sh made wasm/js/${f}`);
  }
  const dir = await mkdtemp(join(tmpdir(), 'ricemath-activity-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', dir],
      { cwd: js, encoding: 'utf8' }));
    const listed = packed[0].files.map((f) => f.path).sort();
    const allowed = new Set([...pkg.files, 'package.json']);
    assert.ok(listed.includes('activity.wasm'), 'tarball holds the .wasm file');
    assert.deepEqual(listed.filter((f) => !allowed.has(f)), [], 'no file outside "files"');

    const app = join(dir, 'app');
    await mkdir(app);
    await writeFile(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(dir, packed[0].filename)], { cwd: app, stdio: 'ignore' });
    const installed = join(app, 'node_modules', '@ricemath', 'activity');
    for (const f of listed) {
      const bytes = await readFile(join(installed, f));
      assert.equal(bytes.includes(Buffer.from('ricemath-activity-rust')), false,
        `packed file ${f} must not contain the text "ricemath-activity-rust" (field files)`);
    }
    const { load } = await import(pathToFileURL(join(installed, 'activity.js')).href);

    const line = fixtureResults().split('\n')
      .map((l) => l.split('\t'))
      .find((f) => f[0] === 'R' && f[1] === 'f64' && f[6] === '0');
    assert.ok(line, 'a successful f64 fixture row');
    const [, , number, , argsHex, wantHex] = line;
    const args = fromHex(argsHex).map(toNumber);
    const want = fromHex(wantHex);

    const byDefault = await load();
    const byBytes = await load(await readFile(join(installed, 'activity.wasm')));
    for (const m of [byDefault, byBytes]) {
      const result = m.f64.call(m.functionNames[Number(number)], args);
      const got = Object.values(result).flatMap((v) => (typeof v === 'number' ? [v] : Array.from(v)))
        .map((v) => (typeof v === 'bigint' ? v : bitsOf(v)));
      assert.deepEqual(got, want);
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
