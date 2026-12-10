import { defineConfig, devices } from "@playwright/test";
import { fileURLToPath } from "node:url";

const PORT = 4173;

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
    // library, the app is built on top of it, and the result is served.
    command: `npm run build && npm run preview -w guchopa-web -- --port ${PORT} --strictPort`,
    cwd: fileURLToPath(new URL("../..", import.meta.url)),
    url: `http://localhost:${PORT}`,
    // A server that is already running could serve an outdated build.
    reuseExistingServer: false,
  },
});
