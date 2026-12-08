// Gate check of .github/workflows/wheels.yml: the workflow publishes pyrmathactivity on a py-v* tag
// with PyPI trusted publishing. Reads the file named by the first argument; exits 1 with a
// "gate: ERROR" line on the first failed rule. Plain text checks, no YAML dependency.
// It also fails when any workflow file in the same folder names the retired runners macos-13 or macos-14.
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const path = process.argv[2];
const text = readFileSync(path, "utf8");
const lines = text.split("\n");

function fail(message) {
  console.error(`gate: ERROR: ${path}: ${message}`);
  process.exit(1);
}

function require(condition, message) {
  if (!condition) fail(message);
}

// The block of one key: from its header line to the next line at the same or a lower indent.
function block(header, indent) {
  const start = lines.indexOf(header);
  require(start !== -1, `missing ${header.trim()}`);
  const sameOrLower = new RegExp(`^ {0,${indent}}\\S`);
  let end = lines.length;
  for (let index = start + 1; index < lines.length; index += 1) {
    if (sameOrLower.test(lines[index])) {
      end = index;
      break;
    }
  }
  return lines.slice(start, end).join("\n");
}

const on = block("on:", 0);
require(!/"v\*"|'v\*'|- v\*/.test(on), "the workflow must not trigger on a v* tag");
require(/^ {4}tags: \["py-v\*"\]$/m.test(on), "the push trigger must be tags [\"py-v*\"]");
require(/^ {2}workflow_dispatch:$/m.test(on), "workflow_dispatch trigger is required");

const publish = block("  publish:", 2);
require(/^ {4}needs: wheels$/m.test(publish), "publish must need the build job wheels");
require(/^ {4}if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)$/m.test(publish), "publish must run only on refs/tags/py-v");
require(/^ {4}runs-on: ubuntu-24\.04$/m.test(publish), "publish must run on ubuntu-24.04");
require(/^ {6}name: pypi$/m.test(publish), "publish environment must be pypi");
require(/^ {6}url: https:\/\/pypi\.org\/p\/pyrmathactivity$/m.test(publish), "publish environment url must be https://pypi.org/p/pyrmathactivity");
require(/^ {6}id-token: write$/m.test(publish), "publish must have id-token: write");
require(/^ {6}contents: read$/m.test(publish), "publish must have contents: read");
require(/^ {10}pattern: wheels-\*$/m.test(publish), "publish must download the wheels-* artifacts");
require(/^ {10}merge-multiple: true$/m.test(publish), "publish must merge the artifacts");
require(/tomllib\.load\(open\("python\/pyproject\.toml"/.test(publish) && /"\$version" != "\$tag"/.test(publish),
  "publish must check the version of python/pyproject.toml against the tag");
require(/exit 1/.test(publish) && /pyrmathactivity-\*\)/.test(publish), "publish must check that every dist file is a pyrmathactivity file");
require(/uses: pypa\/gh-action-pypi-publish@[0-9a-f]{40} # v\S+/.test(publish), "publish must publish with pypa/gh-action-pypi-publish");
require(/^ {10}packages-dir: dist$/m.test(publish), "publish must set packages-dir: dist");

const idTokenLines = lines.filter((line) => /id-token\s*:/.test(line));
require(idTokenLines.length === 1, "id-token must appear exactly once, in publish");
require(publish.includes("id-token: write"), "id-token must be in publish");

for (const [index, line] of lines.entries()) {
  if (/^\s*(?:-\s*)?uses\s*:/.test(line)) {
    require(/^\s*(?:-\s*)?uses: [A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-f]{40} # \S+\s*$/.test(line),
      `line ${index + 1}: every uses line must be pinned to a 40-hex commit with a version comment`);
  }
}

// GitHub retired these runners: a job on macos-13 never gets a runner and a job on macos-14 stops
// with "configuration not supported". Use macos-15-intel (x86_64) and macos-15 (arm64).
const retired = /\bmacos-1[34]\b/;
const folder = dirname(path);
for (const file of readdirSync(folder).filter((name) => /\.ya?ml$/.test(name)).sort()) {
  const fileLines = readFileSync(join(folder, file), "utf8").split("\n");
  const at = fileLines.findIndex((line) => retired.test(line));
  require(at === -1, `${file}: line ${at + 1}: retired macOS runner (use macos-15-intel or macos-15)`);
}
