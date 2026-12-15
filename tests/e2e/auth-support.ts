import { expect, test } from "@playwright/test";
import type { APIRequestContext, Page } from "@playwright/test";

// Gemeinsame Helfer für die Auth-Abnahme (docs/fine-concept-auth.md
// Abschnitte 4-8, 12; docs/design-auth.md Abschnitte 4-6).
//
// Zugangsdaten und Tokens kommen ausschliesslich aus der Umgebung, nie aus dem
// Repository. Die Namen folgen config/env-template beziehungsweise
// config/local-secrets.conf; alles, was dort noch nicht existiert, ist hier
// explizit als E2E_-Variable dokumentiert und führt ohne Wert zu einem
// sichtbaren Skip statt zu einem falsch grünen Test.

declare const process: { env: Record<string, string | undefined> };

/** Liest eine Umgebungsvariable und behandelt leere Werte als nicht gesetzt. */
export function env(name: string): string | undefined {
  const value = process.env[name];
  if (value === undefined || value.trim() === "") {
    return undefined;
  }
  return value.trim();
}

export type Role = "admin" | "user1" | "user2";

export interface Credentials {
  email: string;
  password: string;
}

interface CredentialEnv {
  email: string[];
  password: string[];
}

// RAUTHY_ADMIN_EMAIL/RAUTHY_ADMIN_PASSWORD stammen aus config/env-template.
// Für user1/user2 ist nur die E-Mail-Adresse versioniert; die Passwörter sind
// laut docs/fine-concept-auth.md Abschnitt 3.2 offen und werden als
// RAUTHY_USER1_PASSWORD/RAUTHY_USER2_PASSWORD erwartet.
const CREDENTIAL_ENV: Record<Role, CredentialEnv> = {
  admin: {
    email: ["RAUTHY_ADMIN_EMAIL", "RAUTHY_ADMIN_USER"],
    password: ["RAUTHY_ADMIN_PASSWORD"],
  },
  user1: { email: ["RAUTHY_USER1_EMAIL"], password: ["RAUTHY_USER1_PASSWORD"] },
  user2: { email: ["RAUTHY_USER2_EMAIL"], password: ["RAUTHY_USER2_PASSWORD"] },
};

function firstEnv(names: string[]): string | undefined {
  for (const name of names) {
    const value = env(name);
    if (value !== undefined) {
      return value;
    }
  }
  return undefined;
}

function missingEnv(names: string[]): string {
  return names.filter((name) => env(name) === undefined).join(", ");
}

/** Zugangsdaten einer Rolle oder null, wenn eine Pflichtvariable fehlt. */
export function credentialsFor(role: Role): Credentials | null {
  const names = CREDENTIAL_ENV[role];
  const email = firstEnv(names.email);
  const password = firstEnv(names.password);
  return email !== undefined && password !== undefined ? { email, password } : null;
}

/** Begründung für einen Skip, wenn die Zugangsdaten einer Rolle fehlen. */
export function missingCredentialsReason(role: Role): string {
  const names = CREDENTIAL_ENV[role];
  const missing = [
    missingEnv(names.email),
    missingEnv(names.password),
  ]
    .filter((entry) => entry !== "")
    .join(", ");
  return `Zugangsdaten für ${role} fehlen (${missing}); Werte aus config/local-secrets.conf exportieren.`;
}

// -------------------------------------------------------------------------
// Browser-Login über die IdP-Seite
// -------------------------------------------------------------------------

// Rauthy rendert das Login als HTML-Formular; die genauen IDs sind in den
// Quellen nicht festgelegt (docs/fine-concept-auth.md Abschnitt 13). Die
// Selektoren decken deshalb die üblichen Varianten ab, statt eine
// unverifizierte ID fest zu verdrahten.
const EMAIL_INPUT = 'input[type="email"], input[name="email"], input[name="username"], #email';
// Rauthy hält das Passwortfeld bis zur E-Mail-Eingabe als
// <input hidden type="password"> im DOM; nur das sichtbare Feld zählt.
const PASSWORD_INPUT = 'input[type="password"]:not([hidden])';
// Der Formular-Button heisst "Login"; daneben steht ein zweiter Login-Button
// für Passkeys, der in der DOM-Reihenfolge danach kommt.
const LOGIN_BUTTON = 'button:has-text("Login"), button[type="submit"], input[type="submit"]';
const AUTHORIZE_URL = /\/auth\/v1\/oidc\/authorize/;

/**
 * Belegt, dass die Rauthy-Login-Seite erreicht ist, ohne anzumelden.
 *
 * Rauthy zeigt zuerst nur das E-Mail-Feld; das Passwortfeld ist bis zum
 * Klick auf "Login" versteckt. Merkmal der Login-Seite ist deshalb die
 * E-Mail-Adresse zusammen mit der Authorize-URL, nicht das Passwortfeld.
 */
export async function expectIdpLoginPage(page: Page): Promise<void> {
  await expect(
    page,
    "Die Anmeldung läuft ausschliesslich über die IdP-Seite (FR-01), nicht über ein WebUI-Formular.",
  ).toHaveURL(AUTHORIZE_URL, { timeout: 30_000 });
  await expect(
    page.locator(EMAIL_INPUT).first(),
    "Die Rauthy-Login-Seite zeigt kein E-Mail-Feld.",
  ).toBeVisible({ timeout: 30_000 });
}

/**
 * Meldet den Browser über die Rauthy-Login-Seite an.
 *
 * Der Einstieg ist "/": ohne Session leitet die WebUI auf `/auth/login` und
 * der BFF weiter zur IdP-Seite (docs/design-auth.md Abschnitt 4). Rauthy
 * fragt zuerst die E-Mail-Adresse ab und zeigt das Passwortfeld erst nach
 * dem Klick auf "Login". Danach ist der Rechner benutzbar.
 */
export async function loginThroughIdp(page: Page, credentials: Credentials): Promise<void> {
  await page.goto("/");
  await expectIdpLoginPage(page);

  const emailInput = page.locator(EMAIL_INPUT).first();
  const loginButton = page.locator(LOGIN_BUTTON).first();
  // Die Rauthy-Seite ist eine Svelte-App: der Login-Button wird erst nach der
  // Hydration durch ein input-Ereignis aktiv. Ein fill vor der Hydration kann
  // verloren gehen; deshalb ohne festes sleep erneut fuellen, bis der Button
  // aktiv ist (expect.toPass pollt mit wachsenden Abstaenden).
  await expect(
    async () => {
      await emailInput.fill(credentials.email);
      await expect(loginButton).toBeEnabled({ timeout: 1_000 });
    },
    "Der Login-Button bleibt nach der E-Mail-Eingabe deaktiviert. " +
      "Bleibt das dauerhaft so, blockiert meist die CSP der WebUI " +
      "(services/webui/security-headers.conf) das Bootstrap-Skript der " +
      "Rauthy-Seite; dann laeuft kein JavaScript und kein Eingabe-Ereignis " +
      "kann den Button aktivieren.",
  ).toPass({ timeout: 15_000 });
  await loginButton.click();

  // Erst nach dem Absenden der E-Mail wird das Passwortfeld sichtbar.
  const passwordInput = page.locator(PASSWORD_INPUT).first();
  await expect(
    passwordInput,
    "Nach der E-Mail-Eingabe erscheint kein sichtbares Passwortfeld.",
  ).toBeVisible({ timeout: 30_000 });
  await passwordInput.fill(credentials.password);
  await page.locator(LOGIN_BUTTON).first().click();

  // Nach dem Callback landet der Browser wieder auf der WebUI.
  await expect(
    page.locator("#calculator-form"),
    "Nach dem IdP-Login wurde die WebUI nicht wieder erreicht (Callback/Session fehlgeschlagen).",
  ).toBeVisible({ timeout: 30_000 });
  await expect(page).not.toHaveURL(/\/auth\//);
  // Die Historie lädt nur mit gültiger Session; sonst würde erneut umgeleitet.
  await expect(page.locator("#records-body")).toHaveAttribute("aria-busy", "false");
}

/**
 * Meldet die Seite als Rolle an oder skippt den Test sichtbar, wenn die
 * Zugangsdaten fehlen.
 *
 * Gedacht für `test.beforeEach`: Jede UI-Spec startet damit in einer gültigen
 * Session. Ohne Zugangsdaten wird der Test mit `missingCredentialsReason`
 * übersprungen und nie falsch grün; ein fehlgeschlagener Login bleibt rot.
 */
export async function loginAs(page: Page, role: Role): Promise<void> {
  const credentials = credentialsFor(role);
  test.skip(credentials === null, missingCredentialsReason(role));
  await loginThroughIdp(page, credentials!);
}

// -------------------------------------------------------------------------
// Rauthy-Tokens für die API-Tests
// -------------------------------------------------------------------------

/** Origin des IdP, wie ihn der Browser sieht (nginx terminiert TLS). */
export function idpOrigin(): string {
  return env("E2E_IDP_URL") ?? env("E2E_BASE_URL") ?? "https://localhost:8443";
}

/** Issuer; endet wie in der Konfiguration auf "/". */
export function oidcIssuer(): string {
  const configured = env("E2E_OIDC_ISSUER") ?? env("OIDC_ISSUER");
  if (configured !== undefined) {
    return configured.endsWith("/") ? configured : `${configured}/`;
  }
  return new URL("/auth/v1/", idpOrigin()).toString();
}

// Rauthy stellt die OIDC-Endpunkte unter <Issuer>/oidc/ bereit
// (token, authorize, logout), nicht direkt unter dem Issuer. Verifiziert
// gegen die Discovery des laufenden IdP (Port je Umgebung, hier 8444):
// curl -k -s https://localhost:8444/auth/v1/.well-known/openid-configuration
//   issuer:                 https://localhost:8444/auth/v1/
//   token_endpoint:         https://localhost:8444/auth/v1/oidc/token
//   authorization_endpoint: https://localhost:8444/auth/v1/oidc/authorize
//   end_session_endpoint:   https://localhost:8444/auth/v1/oidc/logout

/** Token-Endpunkt des IdP (überschreibbar für abweichende Pfade). */
export function tokenEndpoint(): string {
  return env("E2E_TOKEN_ENDPOINT") ?? new URL("oidc/token", oidcIssuer()).toString();
}

function roleTokenEnv(role: Role): string {
  return `E2E_${role.toUpperCase()}_TOKEN`;
}

/**
 * Holt ein Access-Token für eine Rolle.
 *
 * Reihenfolge:
 * 1. Ein vorab beschafftes Token aus `E2E_<ROLLE>_TOKEN`.
 * 2. Password Grant gegen den Token-Endpunkt, wenn `E2E_CLIENT_ID`,
 *    `E2E_CLIENT_SECRET` und die Zugangsdaten der Rolle gesetzt sind.
 *
 * Das Bootstrap-Skript (scripts/rauthy-bootstrap.sh) aktiviert für die
 * bestehenden Clients keinen Password Grant; ohne passend konfigurierten
 * Client liefert dieser Weg einen Fehler und keinen stillen Skip.
 *
 * @returns Token oder null, wenn nichts konfiguriert ist (Aufrufer skippt).
 */
export async function userToken(
  request: APIRequestContext,
  role: Role,
): Promise<string | null> {
  const direct = env(roleTokenEnv(role));
  if (direct !== undefined) {
    return direct;
  }
  const credentials = credentialsFor(role);
  const clientId = env("E2E_CLIENT_ID");
  const clientSecret = env("E2E_CLIENT_SECRET");
  if (credentials === null || clientId === undefined || clientSecret === undefined) {
    return null;
  }

  const response = await request.post(tokenEndpoint(), {
    form: {
      grant_type: "password",
      username: credentials.email,
      password: credentials.password,
      scope: env("E2E_SCOPE") ?? "openid profile",
      client_id: clientId,
      client_secret: clientSecret,
    },
  });
  const body = await response.text();
  expect(
    response.ok(),
    `Password Grant für ${role} fehlgeschlagen: HTTP ${response.status()} ${body}`,
  ).toBeTruthy();
  const parsed = JSON.parse(body) as { access_token?: unknown };
  expect(typeof parsed.access_token, "Token-Antwort ohne access_token").toBe("string");
  return parsed.access_token as string;
}

/** Holt ein Token und skippt den Test mit Begründung, wenn nichts konfiguriert ist. */
export async function requireUserToken(
  request: APIRequestContext,
  role: Role,
): Promise<string> {
  const token = await userToken(request, role);
  if (token === null) {
    test.skip(
      true,
      `${roleTokenEnv(role)} fehlt und Password Grant ist nicht konfiguriert ` +
        `(E2E_CLIENT_ID/E2E_CLIENT_SECRET sowie ${missingCredentialsReason(role)}).`,
    );
  }
  return token!;
}

/**
 * Holt ein `client_credentials`-Token des Backend-Clients.
 *
 * Die Audience kommt aus `OIDC_AUDIENCE_BACKEND`, die Client-Zugangsdaten aus
 * `OIDC_CLIENT_ID_BACKEND`/`OIDC_CLIENT_SECRET_BACKEND`
 * (scripts/rauthy-bootstrap.sh, Abschnitt "Backend").
 */
export async function backendClientToken(
  request: APIRequestContext,
): Promise<{ token: string; audience: string } | null> {
  const direct = env("E2E_BACKEND_TOKEN");
  const audience = env("OIDC_AUDIENCE_BACKEND") ?? "backend";
  if (direct !== undefined) {
    return { token: direct, audience };
  }
  const clientId = env("OIDC_CLIENT_ID_BACKEND");
  const clientSecret = env("OIDC_CLIENT_SECRET_BACKEND");
  if (clientId === undefined || clientSecret === undefined) {
    return null;
  }

  const response = await request.post(tokenEndpoint(), {
    form: {
      grant_type: "client_credentials",
      audience,
      client_id: clientId,
      client_secret: clientSecret,
    },
  });
  const body = await response.text();
  expect(
    response.ok(),
    `client_credentials für den Backend-Client fehlgeschlagen: HTTP ${response.status()} ${body}`,
  ).toBeTruthy();
  const parsed = JSON.parse(body) as { access_token?: unknown };
  expect(typeof parsed.access_token, "Token-Antwort ohne access_token").toBe("string");
  return { token: parsed.access_token as string, audience };
}

/** Authorization-Header für einen Bearer-Token. */
export function bearer(token: string): Record<string, string> {
  return { Authorization: `Bearer ${token}` };
}
