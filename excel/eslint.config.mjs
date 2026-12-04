import { createRequire } from "node:module";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(
  join(
    process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools"),
    "package.json",
  ),
);
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = dirname(fileURLToPath(import.meta.url));
const config = ts.readConfigFile(join(root, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const program = ts.createProgram({
  rootNames: [...parsed.fileNames, ...ts.sys.readDirectory(join(root, "tests"), [".ts"])],
  options: {
    ...parsed.options,
    types: ["node"],
    typeRoots: [join(dirname(require.resolve("typescript/package.json")), "../@types")],
  },
});

export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program] } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
