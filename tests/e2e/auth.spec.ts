import { expect, test } from "@playwright/test";
import {
  credentialsFor,
  expectIdpLoginPage,
  loginThroughIdp,
  missingCredentialsReason,
} from "./auth-support";
import { submitCalculation } from "./support";

// Abnahme FR-01/FR-05 (docs/SPECS.md §15):
// - Die einzige Login-Seite ist die des IdP; die WebUI hat kein eigenes
//   Login-Formular.
// - Der BFF hält die Session in einem Cookie mit HttpOnly, Secure und
//   SameSite; das Access-Token bleibt im Speicher und liegt nicht im
//   localStorage (auch kein Refresh-Token).
// - Ohne Session sind Rechnen und Historie nicht verfügbar.
// - /healthz und /api/health bleiben die dokumentierten Ausnahmen.
// Details: docs/design-auth.md Abschnitte 4 und 11,
// docs/fine-concept-auth.md Abschnitte 6-8.

const JWT_LIKE = /^[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+$/;

test.describe("Browser-Anmeldung über Rauthy", () => {
  // Diese Prüfung braucht keine Zugangsdaten: sie belegt nur die Umleitung.
  test("ohne Session führt / zur IdP-Login-Seite und /api/history ist 401", async ({
    page,
    request,
  }) => {
    const response = await request.get("/api/history");
    expect(response.status()).toBe(401);
    expect(response.headers()["www-authenticate"]).toMatch(/^Bearer /);
    const body = (await response.json()) as { detail?: unknown };
    expect(typeof body.detail).toBe("string");
    expect((body.detail as string).length).toBeGreaterThan(0);

    await page.goto("/");
    // Rauthy zeigt zuerst nur das E-Mail-Feld; das Passwortfeld erscheint erst
    // nach dem Klick auf "Login". Die Umleitung wird deshalb über die
    // Authorize-URL und das E-Mail-Feld belegt, nicht über das Passwortfeld.
    await expectIdpLoginPage(page);
  });

  test("Login über die IdP-Seite: Rechner nutzbar, Session-Cookie HttpOnly, kein Token im Web Storage", async ({
    page,
    context,
  }) => {
    const credentials = credentialsFor("admin");
    test.skip(credentials === null, missingCredentialsReason("admin"));

    await loginThroughIdp(page, credentials!);

    // Die Rechenfunktion ist erst mit gültiger Session nutzbar.
    await submitCalculation(page, "2", "+", "3");
    await expect(page.locator("#current-result")).toHaveText("5");

    const cookies = await context.cookies();
    const httpOnlyCookies = cookies.filter((cookie) => cookie.httpOnly);
    expect(
      httpOnlyCookies.length,
      "Die BFF-Session muss in einem HttpOnly-Cookie liegen.",
    ).toBeGreaterThan(0);
    for (const cookie of httpOnlyCookies) {
      expect(["Lax", "Strict"], `SameSite von ${cookie.name}`).toContain(cookie.sameSite);
      if (page.url().startsWith("https://")) {
        expect(cookie.secure, `Secure von ${cookie.name}`).toBe(true);
      }
      expect(JWT_LIKE.test(cookie.value), `Cookie ${cookie.name} trägt ein JWT`).toBe(false);
    }
    // Kein JWT in einem für Skripte lesbaren Cookie.
    for (const cookie of cookies.filter((cookie) => !cookie.httpOnly)) {
      expect(JWT_LIKE.test(cookie.value), `Nicht-HttpOnly-Cookie ${cookie.name}`).toBe(false);
    }

    const storage = await page.evaluate(() => ({
      local: Object.entries(window.localStorage),
      session: Object.entries(window.sessionStorage),
    }));
    for (const [key, value] of [...storage.local, ...storage.session]) {
      expect(JWT_LIKE.test(value), `Web Storage ${key} enthält ein JWT`).toBe(false);
      expect(value.includes("eyJ"), `Web Storage ${key} enthält ein JWT-Fragment`).toBe(false);
    }
  });

  test("Logout beendet die Session", async ({ page }) => {
    const credentials = credentialsFor("admin");
    test.skip(credentials === null, missingCredentialsReason("admin"));

    await loginThroughIdp(page, credentials!);
    // Vor dem Logout ist die Session gültig.
    expect((await page.request.get("/api/history")).status()).toBe(200);

    await page.goto("/auth/logout");

    // Das Session-Cookie ist gelöscht; die Historie verlangt erneut eine
    // Anmeldung. Das IdP-Logout selbst kann eine eigene Seite zeigen.
    await expect
      .poll(async () => (await page.request.get("/api/history")).status(), {
        timeout: 15_000,
      })
      .toBe(401);
  });
});

test.describe("Health-Ausnahmen ohne Anmeldung", () => {
  test("/healthz und /api/health antworten ohne Session", async ({ request }) => {
    const liveness = await request.get("/healthz");
    expect(liveness.status()).toBe(200);
    expect((await liveness.text()).trim()).toBe("ok");

    const health = await request.get("/api/health");
    expect(health.status()).toBe(200);
    const body = (await health.json()) as { status?: unknown };
    expect(["ok", "degraded"]).toContain(body.status);
  });
});
