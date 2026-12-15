import { expect, test as base } from "@playwright/test";
import type { APIRequestContext, APIResponse, Browser } from "@playwright/test";
import {
  backendClientToken,
  bearer,
  credentialsFor,
  loginAs,
  missingCredentialsReason,
} from "./auth-support";
import type { Role } from "./auth-support";

// Abnahme FR-02/FR-03/FR-06 (docs/SPECS.md §15):
// - Jede Komponente prüft Tokens selbst; ohne gültige Identität gibt es 401
//   mit WWW-Authenticate.
// - `user` sieht nur die neuesten 10 eigenen Einträge, `admin` die Union der
//   neuesten 10 je Nutzer (höchstens 30 Zeilen).
// - Eigene Einträge sind lesbar, fremde nur für `admin`; jeder Fehlschlag bei
//   /api/results/{id} ist einheitlich 404 ohne Existenz-Offenbarung.
// Details: docs/design-auth.md Abschnitte 6 und 8,
// docs/fine-concept-auth.md Abschnitte 7, 8 und 12.
//
// Die API-Tests sprechen /api/... über den Playwright request-Kontext an. Für
// Rollen-API-Aufrufe entsteht je Rolle eine echte Browser-Session: loginAs
// meldet sich über die IdP-Seite an, und context.request teilt deren Cookies.
// Ein Password Grant wird nicht vorausgesetzt, weil Rauthy ihn nicht anbietet;
// ohne Zugangsdaten skippt der Test sichtbar.

interface Entry {
  calculation_id: string;
  operand_a: string;
  operator: string;
  operand_b: string;
  result: string;
  created_at: string;
}

async function expectStatus(response: APIResponse, status: number, label: string): Promise<void> {
  if (response.status() !== status) {
    throw new Error(`${label}: HTTP ${response.status()} ${await response.text()}`);
  }
}

// Eine Rolle anmelden und ihren request-Kontext (mit den Session-Cookies)
// bereitstellen. Fehlende Zugangsdaten skippen sichtbar, nie falsch grün.
async function useRoleSession(
  browser: Browser,
  role: Role,
  use: (request: APIRequestContext) => Promise<void>,
): Promise<void> {
  test.skip(credentialsFor(role) === null, missingCredentialsReason(role));
  // Manuell erzeugte Kontexte erben die `use`-Optionen nicht; baseURL und
  // ignoreHTTPSErrors sind aber für WebUI-Aufrufe und den Dev-CA-Stack nötig.
  const { baseURL, ignoreHTTPSErrors } = test.info().project.use;
  const context = await browser.newContext({ baseURL, ignoreHTTPSErrors });
  try {
    await loginAs(await context.newPage(), role);
    await use(context.request);
  } finally {
    await context.close();
  }
}

const test = base.extend<{
  user1Api: APIRequestContext;
  user2Api: APIRequestContext;
  adminApi: APIRequestContext;
}>({
  user1Api: async ({ browser }, use) => {
    await useRoleSession(browser, "user1", use);
  },
  user2Api: async ({ browser }, use) => {
    await useRoleSession(browser, "user2", use);
  },
  adminApi: async ({ browser }, use) => {
    await useRoleSession(browser, "admin", use);
  },
});

async function loadEntries(request: APIRequestContext): Promise<Entry[]> {
  const response = await request.get("/api/history");
  await expectStatus(response, 200, "GET /api/history");
  const body = (await response.json()) as { items?: unknown };
  expect(Array.isArray(body.items)).toBe(true);
  const items = body.items as Entry[];
  for (const item of items) {
    expect(item).toMatchObject({
      calculation_id: expect.stringMatching(/^[0-9a-f-]{36}$/),
      operand_a: expect.any(String),
      operator: expect.stringMatching(/^[+\-*/]$/),
      operand_b: expect.any(String),
      result: expect.any(String),
      created_at: expect.any(String),
    });
    expect(Number.isNaN(new Date(item.created_at).getTime())).toBe(false);
  }
  return items;
}

async function calculate(
  request: APIRequestContext,
  operandA: string,
  operator: string,
  operandB: string,
): Promise<Entry> {
  const response = await request.post("/api/calculate", {
    data: { operand_a: operandA, operator, operand_b: operandB },
  });
  await expectStatus(response, 200, "POST /api/calculate");
  const created = (await response.json()) as Entry;
  expect(created.calculation_id).toMatch(/^[0-9a-f-]{36}$/);
  return created;
}

function idsOf(items: Entry[]): string[] {
  return items.map((item) => item.calculation_id);
}

test.describe("/api ohne Token", () => {
  test("rechnen, Liste und Einzelabruf antworten 401 mit Challenge", async ({ request }) => {
    const calls: Array<[string, APIResponse]> = [
      [
        "POST /api/calculate",
        await request.post("/api/calculate", {
          data: { operand_a: "1", operator: "+", operand_b: "1" },
        }),
      ],
      ["GET /api/history", await request.get("/api/history")],
      [
        "GET /api/results/{id}",
        await request.get("/api/results/00000000-0000-0000-0000-000000000000"),
      ],
    ];
    for (const [label, response] of calls) {
      expect(response.status(), label).toBe(401);
      expect(response.headers()["www-authenticate"], label).toMatch(/^Bearer /);
      const body = (await response.json()) as { detail?: unknown };
      expect(typeof body.detail, label).toBe("string");
    }
  });
});

test.describe("Rollen und Eigentum", () => {
  test("user sieht in der Liste nur eigene Einträge", async ({ user1Api, user2Api }) => {
    // Beide legen je einen Eintrag an; die IDs sind der Beweis der Trennung.
    const entryOfUser2 = await calculate(user2Api, "202", "*", "2");
    const entryOfUser1 = await calculate(user1Api, "101", "+", "1");

    const entriesOfUser1 = await loadEntries(user1Api);
    const entriesOfUser2 = await loadEntries(user2Api);

    expect(idsOf(entriesOfUser1)).toContain(entryOfUser1.calculation_id);
    expect(idsOf(entriesOfUser1), "user1 sieht fremde Einträge").not.toContain(
      entryOfUser2.calculation_id,
    );
    expect(idsOf(entriesOfUser2)).toContain(entryOfUser2.calculation_id);
    expect(idsOf(entriesOfUser2), "user2 sieht fremde Einträge").not.toContain(
      entryOfUser1.calculation_id,
    );

    // Anzeigegrenze für `user`: höchstens zehn eigene Zeilen.
    expect(entriesOfUser1.length).toBeLessThanOrEqual(10);
    expect(entriesOfUser2.length).toBeLessThanOrEqual(10);
  });

  test("admin sieht die Union der Einträge aller Nutzer, höchstens 30 Zeilen", async ({
    adminApi,
    user1Api,
    user2Api,
  }) => {
    const entryOfUser1 = await calculate(user1Api, "303", "-", "3");
    const entryOfUser2 = await calculate(user2Api, "404", "/", "4");

    const entriesOfAdmin = await loadEntries(adminApi);
    const adminIds = idsOf(entriesOfAdmin);

    expect(adminIds, "admin sieht die Einträge von user1 nicht").toContain(
      entryOfUser1.calculation_id,
    );
    expect(adminIds, "admin sieht die Einträge von user2 nicht").toContain(
      entryOfUser2.calculation_id,
    );
    expect(entriesOfAdmin.length).toBeLessThanOrEqual(30);
  });

  test("fremde Einträge sind 404, eigene und admin lesbar, ohne Existenz-Offenbarung", async ({
    adminApi,
    user1Api,
    user2Api,
  }) => {
    const entry = await calculate(user1Api, "55", "+", "5");

    const own = await user1Api.get(`/api/results/${entry.calculation_id}`);
    await expectStatus(own, 200, "GET /api/results/{id} als Eigentümer");
    const ownBody = (await own.json()) as Entry;
    expect(ownBody.calculation_id).toBe(entry.calculation_id);
    expect(ownBody.result).toBe("60");

    const foreign = await user2Api.get(`/api/results/${entry.calculation_id}`);
    expect(foreign.status(), "user2 darf fremden Eintrag nicht sehen").toBe(404);

    // Ein nicht vorhandener Eintrag muss identisch aussehen wie ein fremder.
    const missing = await user2Api.get(
      "/api/results/00000000-0000-0000-0000-000000000000",
    );
    expect(missing.status()).toBe(404);
    expect(await foreign.text()).toBe(await missing.text());

    const asAdmin = await adminApi.get(`/api/results/${entry.calculation_id}`);
    await expectStatus(asAdmin, 200, "GET /api/results/{id} als admin");
  });

  test("ein client_credentials-Token des Backend-Clients ist keine Nutzer-Session", async ({
    request,
  }) => {
    const backend = await backendClientToken(request);
    test.skip(
      backend === null,
      "OIDC_CLIENT_ID_BACKEND/OIDC_CLIENT_SECRET_BACKEND fehlen; Werte aus config/local-secrets.conf exportieren.",
    );

    const response = await request.get("/api/history", {
      headers: bearer(backend!.token),
    });
    expect(
      [401, 403],
      "Ein Service-Token ohne Nutzeridentität darf keine per-User-Historie öffnen.",
    ).toContain(response.status());
    if (response.status() === 200) {
      // Falls die API Service-Tokens künftig annimmt: nie fremde Zeilen liefern.
      expect(((await response.json()) as { items?: unknown[] }).items ?? []).toHaveLength(0);
    }
  });
});
