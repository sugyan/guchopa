import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import { defineConfig, globalIgnores } from "eslint/config";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig(
  // Everything that is not part of the npm workspace, and everything generated.
  globalIgnores([
    "crates/",
    "target/",
    "**/node_modules/",
    "**/dist/",
    "**/dist-subpath/",
    "**/pkg/",
    "**/generated/",
    "**/coverage/",
    "**/test-results/",
    "**/playwright-report/",
  ]),
  {
    files: ["**/*.js"],
    extends: [js.configs.recommended],
    languageOptions: { globals: globals.node },
  },
  {
    files: ["**/*.{ts,tsx}"],
    extends: [
      js.configs.recommended,
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
      reactHooks.configs.flat.recommended,
    ],
    languageOptions: {
      globals: globals.browser,
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      // Unions tagged by `kind` are the backbone of the engine contract: a
      // switch that misses a variant must not compile.
      "@typescript-eslint/switch-exhaustiveness-check": [
        "error",
        { considerDefaultExhaustiveForUnions: true },
      ],
      "@typescript-eslint/consistent-type-imports": "error",
      "@typescript-eslint/restrict-template-expressions": ["error", { allowNumber: true }],
    },
  },
  {
    // Tool configuration, the tests against the built engine and the
    // end-to-end tests run in Node.
    files: ["packages/*/*.config.ts", "packages/*/contract/**/*.ts", "packages/*/e2e/**/*.ts"],
    languageOptions: { globals: globals.node },
  },
);
