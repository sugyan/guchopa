import { defineConfig, devices } from "@playwright/test";
import { fileURLToPath } from "node:url";

// The port of the server that the tests start; the server of the build for
// a sub-path takes the next one. Set E2E_PORT when the defaults are taken,
// for example by the tests of another checkout on the same machine.
const PORT = Number(process.env.E2E_PORT ?? 4173);
if (!Number.isInteger(PORT) || PORT < 1 || PORT > 65534) {
  throw new Error(`E2E_PORT is not a port: ${process.env.E2E_PORT ?? ""}`);
}

/** The path under which the second build is made and served, as on a host that shares its domain. */
const SUB_PATH = "/guchopa/";
/** Where the second build goes, next to `dist`, which it must not replace. */
const SUB_PATH_DIST = "dist-subpath";

const root = fileURLToPath(new URL("../..", import.meta.url));
const preview = "npm run preview -w guchopa-web --";

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  forbidOnly: process.env.CI !== undefined,
  reporter: "list",
  use: { trace: "off" },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"], baseURL: `http://localhost:${PORT}` },
    },
    {
      // The smoke test once more, on the build for a sub-path: the page, its
      // worker and the WebAssembly module all have to be found there.
      name: "chromium-subpath",
      testMatch: "smoke.spec.ts",
      use: { ...devices["Desktop Chrome"], baseURL: `http://localhost:${PORT + 1}${SUB_PATH}` },
    },
  ],
  // The tests run against the production bundle: the player is built as a
  // library, the app is built on top of it, and the result is served. The
  // servers are the tests' own and are started one after the other, so a
  // preview that someone else runs for this project is no reason not to
  // start them, and a server that is already running, which could serve an
  // outdated build, is never used.
  webServer: [
    {
      command: `npm run build && ${preview} --port ${PORT} --strictPort --bypass-lock`,
      cwd: root,
      url: `http://localhost:${PORT}`,
      reuseExistingServer: false,
    },
    {
      // The player is built by now; only the app is built again.
      command:
        `npm run build -w guchopa-web -- --outDir ${SUB_PATH_DIST} && ` +
        `${preview} --outDir ${SUB_PATH_DIST} --port ${PORT + 1} --strictPort --bypass-lock`,
      cwd: root,
      env: { BASE_PATH: SUB_PATH },
      url: `http://localhost:${PORT + 1}${SUB_PATH}`,
      reuseExistingServer: false,
    },
  ],
});
