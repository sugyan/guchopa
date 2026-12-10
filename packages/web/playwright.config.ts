import { defineConfig, devices } from "@playwright/test";
import { fileURLToPath } from "node:url";

// The port of the server that the tests start. Set E2E_PORT when the default
// is taken, for example by the tests of another checkout on the same machine.
const PORT = Number(process.env.E2E_PORT ?? 4173);
if (!Number.isInteger(PORT) || PORT < 1 || PORT > 65535) {
  throw new Error(`E2E_PORT is not a port: ${process.env.E2E_PORT ?? ""}`);
}

export default defineConfig({
  testDir: "e2e",
  fullyParallel: true,
  forbidOnly: process.env.CI !== undefined,
  reporter: "list",
  use: {
    baseURL: `http://localhost:${PORT}`,
    trace: "off",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    // The tests run against the production bundle: the player is built as a
    // library, the app is built on top of it, and the result is served. The
    // server is the tests' own, so a preview that someone else runs for this
    // project is no reason not to start it.
    command: `npm run build && npm run preview -w guchopa-web -- --port ${PORT} --strictPort --bypass-lock`,
    cwd: fileURLToPath(new URL("../..", import.meta.url)),
    url: `http://localhost:${PORT}`,
    // A server that is already running could serve an outdated build.
    reuseExistingServer: false,
  },
});
