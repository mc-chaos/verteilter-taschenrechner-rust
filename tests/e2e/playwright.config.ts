import { defineConfig } from "@playwright/test";

// Die E2E-Suite läuft gegen den gestarteten Compose-Stack ausschließlich über
// den exponierten WebUI-Port. TASK-91: Der Stack endet an https://localhost:8140
// (docs/SPECS.md §15, FR-05; Port-Block 8140-8149); E2E_BASE_URL überschreibt
// die Basis, damit ein Lauf gegen einen anderen Port möglich bleibt. Hier
// wird kein Port fest verdrahtet, der nicht überschreibbar wäre.
const { E2E_BASE_URL } = process.env;
const baseURL = E2E_BASE_URL ?? "https://localhost:8140";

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
    // TASK-91: Der Stack endet an https://localhost:8140 mit Leaf-Zertifikaten
    // der Dev-CA step-ca (docs/SPECS.md §15, FR-05). Für HTTP-Basen ist die
    // Option wirkungslos.
    //
    // Probelauf für TASK-33.13: Der Chromium-Browserkontext vertraut der Dev-CA
    // nicht über NODE_EXTRA_CA_CERTS; ohne diese Option bricht er mit
    // net::ERR_CERT_AUTHORITY_INVALID ab. Für Browserkontexte bleibt die Option
    // deshalb der einzige Weg. Die TLS-Kette wird nicht vom Browser, sondern
    // strikt per APIRequestContext in tls.spec.ts geprüft (ignoreHTTPSErrors:
    // false, CA-Root über NODE_EXTRA_CA_CERTS). Diese Option täuscht dort keine
    // Prüfung vor.
    ignoreHTTPSErrors: true,
    trace: "retain-on-failure",
  },
});
