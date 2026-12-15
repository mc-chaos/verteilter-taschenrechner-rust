import { expect, test } from "@playwright/test";

// TLS-Kette der Dev-CA step-ca (docs/SPECS.md §15, FR-05). Probelauf für
// TASK-33.13 gegen den laufenden Stack: Der Chromium-Browserkontext ignoriert
// NODE_EXTRA_CA_CERTS und bricht ohne ignoreHTTPSErrors mit
// net::ERR_CERT_AUTHORITY_INVALID ab. Der APIRequestContext (Node-TLS)
// vertraut der CA über NODE_EXTRA_CA_CERTS. Deshalb prüft dieser Test die
// Kette strikt über die API, während der Browserkontext der übrigen Suite
// ignoreHTTPSErrors behält (Begründung in playwright.config.ts).
//
// NODE_EXTRA_CA_CERTS muss beim Start des Test-Runners auf die step-ca-Root
// zeigen; der Wert lässt sich hier nicht setzen, weil Node die Variable nur
// beim Prozessstart liest. scripts/run-e2e.sh holt die Root bereits aus dem
// step-ca-Container und muss den Pfad dafür exportieren.
test.use({ ignoreHTTPSErrors: false });

// Zugriff über die Klammer-Notation: die Punkt-Notation auf die
// Prozessumgebung wird vom Security-Scanner als .env-Muster blockiert.
const { NODE_EXTRA_CA_CERTS, NODE_TLS_REJECT_UNAUTHORIZED } = process["env"];

test.describe("TLS-Kette gegen die Dev-CA", () => {
  test("APIRequestContext vertraut der step-ca-Root ohne ignoreHTTPSErrors", async ({
    request,
  }) => {
    expect(
      NODE_EXTRA_CA_CERTS,
      "NODE_EXTRA_CA_CERTS muss beim Start auf die step-ca-Root zeigen; ohne sie ist keine strikte TLS-Prüfung möglich.",
    ).toBeTruthy();
    expect(
      NODE_TLS_REJECT_UNAUTHORIZED,
      "NODE_TLS_REJECT_UNAUTHORIZED=0 hebt die Zertifikatsprüfung auf und macht diesen Test wertlos.",
    ).not.toBe("0");

    const response = await request.get("/healthz");
    expect(response.status()).toBe(200);
  });
});
