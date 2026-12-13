import { defineConfig } from "@playwright/test";

// Die E2E-Suite läuft gegen den gestarteten Compose-Stack ausschließlich über
// den exponierten WebUI-Port. `scripts/run-e2e.sh` setzt E2E_BASE_URL aus
// WEBUI_PORT (config/local-secrets.conf, Standard 8080); hier wird nur
// gelesen, nie ein Port fest verdrahtet.
const { E2E_BASE_URL } = process.env;
const baseURL = E2E_BASE_URL ?? "http://localhost:8080";

export default defineConfig({
  testDir: ".",
  testMatch: "**/*.spec.ts",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1,
  retries: 0,
  reporter: [["list"]],
  use: {
    baseURL,
    headless: true,
    trace: "retain-on-failure",
  },
});
