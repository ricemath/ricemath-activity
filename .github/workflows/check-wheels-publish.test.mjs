import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const checker = join(here, "check-wheels-publish.mjs");
const real = readFileSync(join(here, "wheels.yml"), "utf8");

// Runs the check on a copy of wheels.yml with one replacement applied.
function check(content) {
  const dir = mkdtempSync(join(tmpdir(), "wheels-publish-"));
  try {
    const file = join(dir, "wheels.yml");
    writeFileSync(file, content);
    return spawnSync(process.execPath, [checker, file], { encoding: "utf8", timeout: 5000 });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function replaced(from, to) {
  assert.ok(real.includes(from), `fixture text not found: ${from}`);
  return real.replace(from, to);
}

test("Given the head wheels.yml, when the check runs, then it passes", () => {
  const result = check(real);
  assert.equal(result.status, 0, result.stderr);
});

test("Given the repository wheels.yml, when the check runs on it, then it passes", () => {
  const result = spawnSync(process.execPath, [checker, join(root, ".github/workflows/wheels.yml")], { encoding: "utf8", timeout: 5000 });
  assert.equal(result.status, 0, result.stderr);
});

const failing = [
  ["a v* tag trigger", replaced('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]'), /must not trigger on a v\* tag/],
  ["no py-v tag trigger", replaced('tags: ["py-v*"]', 'tags: ["v*"]'), /v\* tag/],
  ["no publish job", replaced("  publish:\n", "  release-check:\n"), /missing publish:/],
  ["publish without the build job", replaced("    needs: wheels\n", "    needs: []\n"), /must need the build job wheels/],
  ["a wrong environment url", replaced("https://pypi.org/p/pyrmathactivity", "https://pypi.org/p/other"), /environment url/],
  ["the version check on another file", replaced('open("python/pyproject.toml"', 'open("pyproject.toml.txt"'), /version of python\/pyproject\.toml/],
  ["the retired runner macos-13", replaced("jobs:\n", "jobs:\n  old:\n    runs-on: macos-13\n"), /retired macOS runner/],
  ["the retired runner macos-14", replaced("jobs:\n", "jobs:\n  old:\n    runs-on: macos-14\n"), /retired macOS runner/],
  ["an unpinned action", replaced("pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3","pypa/gh-action-pypi-publish@v1.14.3"), /must publish with pypa|40-hex commit/],
  ["an action without a version comment", replaced("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1", "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"), /40-hex commit/],
  ["id-token in a build job", replaced("on:\n  push:", "permissions:\n  contents: read\n  id-token: write\non:\n  push:").replace("permissions:\n  contents: read\njobs:", "jobs:"), /id-token must appear exactly once/],
];

for (const [name, content, message] of failing) {
  test(`Given ${name}, when the check runs, then it fails`, () => {
    const result = check(content);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: .*wheels\.yml: /);
    assert.match(result.stderr, message);
  });
}
