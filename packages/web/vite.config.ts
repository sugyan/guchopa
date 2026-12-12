import react from "@vitejs/plugin-react";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const playerSource = fileURLToPath(new URL("../player/src", import.meta.url));

export default defineConfig(({ command, mode }) => ({
  // The path the app is served under, for hosts that do not serve it from
  // the root of their domain.
  base: process.env.BASE_PATH ?? "/",
  plugins: [react()],
  worker: {
    // The engine runs in a module worker, which imports the JavaScript of
    // the WebAssembly module.
    format: "es",
  },
  resolve: {
    // The development server and the unit tests read the player from its
    // sources, so a change shows up without a build. The production build
    // uses the built package, exactly as another app would.
    alias:
      command === "serve" || mode === "test"
        ? [
            { find: /^guchopa-player$/, replacement: `${playerSource}/index.ts` },
            { find: /^guchopa-player\/testing$/, replacement: `${playerSource}/testing/index.ts` },
            {
              find: /^guchopa-player\/styles\.css$/,
              replacement: `${playerSource}/styles/index.css`,
            },
          ]
        : [],
  },
  test: {
    environment: "happy-dom",
    setupFiles: ["src/test-setup.ts"],
    // The tests of `contract/` run the built engine in Node; each of them
    // says so in its first line. Those of `scripts/` test the scripts.
    include: ["src/**/*.test.{ts,tsx}", "contract/**/*.test.ts", "scripts/**/*.test.js"],
  },
}));
