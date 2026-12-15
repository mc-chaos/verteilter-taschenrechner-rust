import { defineConfig } from "@playwright/test";

// Die E2E-Suite läuft gegen den gestarteten Compose-Stack ausschließlich über
// den exponierten WebUI-Port. M11 endet an https://localhost:8443
// (docs/SPECS.md §15, FR-05); E2E_BASE_URL überschreibt die Basis, damit ein
// Lauf gegen einen anderen Port möglich bleibt. Hier wird kein Port fest
// verdrahtet, der nicht überschreibbar wäre.
const { E2E_BASE_URL } = process.env;
const baseURL = E2E_BASE_URL ?? "https://localhost:8443";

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
    // M11 endet an https://localhost:8443 mit Leaf-Zertifikaten der Dev-CA
    // step-ca (docs/SPECS.md §15, FR-05). Für HTTP-Basen ist die Option wirkungslos.
    ignoreHTTPSErrors: true,
    trace: "retain-on-failure",
  },
});
