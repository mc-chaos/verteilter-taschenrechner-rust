# PDR-002: Authentifizierung, Rollen und per-User-Historie

[README.md](../README.md) → [docs/index.md](index.md) →
**pdr-0002-auth-rollen-und-per-user-historie.md**

Vorlage: [templates/pdr.md](templates/pdr.md). Dieses Dokument
hält die bestätigten Entscheidungen des Menschen und die
Antworten des Schwesterprojekts
`Verteilter-Taschenrechner-Java` vom 2026-12-14 fest. Es
ergänzt [PDR-0001](pdr-0001-anonymer-dezimalrechner.md),
ändert aber dessen Ist-Zustand nicht rückwirkend.

- **Status:** accepted
- **Datum:** 2026-12-14
- **Autor:** `governance` (chronicler)
- **Task-ID:** `TASK-33.3`

## Produktkontext

Heute gibt es keine Authentifizierung und keine
Autorisierung (AuthN/AuthZ). Alle Nutzer rechnen anonym,
und die Historie ist global: Die neuesten Einträge aller
Nutzer werden gemeinsam gelesen
(`ORDER BY created_at DESC LIMIT 10`).

Multi-User-Betrieb ist gewollt. Der Identity Provider (IdP)
läuft im Compose-Setup, und die lokale TLS-Verschlüsselung
erfolgt über eine eigene Dev-CA. Damit werden Konten,
Rollen und eine Historie je Nutzer eingeführt.

## Nutzer und Nutzung

Es gibt drei Nutzer: `admin`, `user1` und `user2`. Es gibt
zwei Rollen: `admin` und `user`. Der Nutzer `admin` hat die
Rolle `admin`; die Nutzer `user1` und `user2` haben die
Rolle `user`.

Normale Nutzer sehen nur die eigenen Einträge. Der
`admin` sieht zusätzlich die Einträge der anderen Nutzer
nach den Regeln in D2 und D3.

## Auswahl

- **D1 Nutzer und Rollen:** Drei Nutzer (`admin`, `user1`,
  `user2`) und zwei Rollen (`admin`, `user`). `admin` hat
  die Rolle `admin`, `user1` und `user2` die Rolle `user`.
- **D2 Anzeige:** Jeder Nutzer sieht die neuesten 10
  eigenen Einträge. `admin` sieht die Union der neuesten
  10 je Nutzer, höchstens 30 Zeilen (C1).
- **D3 Einzelzugriff:** `GET /api/results/{id}` — `admin`
  darf fremde normale Einträge öffnen, fremde
  Timeout-Einträge nie, auch nicht als `admin`. Ohne
  Offenbarung der Existenz; serverseitig durchgesetzt (C2).
- **D4 Retention:** Die neuesten 10 gelten nur für
  `user1` und `user2`. Einträge von `admin` bleiben
  ungetrimmt (C4).
- **D5 Herrenlose Einträge:** Alt-Einträge ohne Eigentümer
  werden dem `admin` zugeordnet. Nichts wird gelöscht
  oder verborgen. Danach gelten D4 und D2 (C3).
- **D6 IdP:** Rauthy 0.38.3, per Tag gepinnt, im
  Compose-Setup.
- **D7 TLS:** `step-ca` als eigener Container mit
  JWK-Provisioner ohne ACME. Kurzlebige Leaf-Zertifikate
  (etwa 24 h), Erneuerung per Daemon im `webui`-Container:

  ```bash
  step ca renew --daemon --exec "nginx -s reload"
  ```

  `nginx` bleibt TLS-Terminator; die ursprüngliche
  Portentscheidung war `8443` wegen `cap_drop ALL`.

  **Aktueller Stand (TASK-91):** Die WebUI verwendet
  `8140` aus dem bestätigten Port-Block `8140`–`8149`;
  TLS bleibt Pflicht. Der Port bleibt unprivilegiert.
- **D8 E2E:** Browser-Login und API-Tests mit Token.

## Begründung

Rauthy hält den lokalen IdP klein und im Compose-Setup
prüfbar. `step-ca` mit kurzlebigen Zertifikaten liefert
die Dev-TLS des bestehenden Terminators `nginx` ohne
manuelle Zertifikatpflege. Die Sichtregeln D2 bis D5 trennen
eigene, fremde und herrenlose Einträge eindeutig.

## Alternativen

- **Keycloak als IdP — verworfen:** 477 MB, 17 s Start,
  OIDC lokal erst nach `sslRequired=NONE`; Spike in
  `TASK-33.2`.
- **Kanidm — verworfen:** Durch die Rauthy-Entscheidung
  (D6) verworfen.
- **TLS direkt in den Diensten — verworfen:** `nginx`
  bleibt zentraler TLS-Terminator (D7).

## Konsequenzen

### Positiv

- Die Historie ist je Nutzer getrennt; `user1` und
  `user2` sehen nur die eigenen neuesten 10 Einträge.
- Der Einzelzugriff ist serverseitig durchgesetzt und
  offenbart die Existenz fremder Einträge nicht.
- Herrenlose Alt-Einträge bleiben sichtbar und werden
  dem `admin` zugeordnet, statt gelöscht oder verborgen
  zu werden.
- IdP und Dev-CA laufen lokal im Compose-Setup; der
  Browser-Login ist Ende-zu-Ende testbar.

### Negativ

- Compose braucht je einen zusätzlichen Container für
  Rauthy und `step-ca`.
- Die Erneuerung der Leaf-Zertifikate hängt am Daemon im
  `webui`-Container.
- Einträge von `admin` werden nicht getrimmt und können
  unbegrenzt wachsen.

### Risiken

- Falsche Fehlerantworten bei D3 könnten die Existenz
  fremder Einträge offenbaren; die Prüfung muss
  serverseitig und einheitlich erfolgen.
- Läuft die Erneuerung nicht, laufen die kurzlebigen
  Zertifikate nach etwa 24 h ab.
- Falsche Rollenzuordnung in D1 würde die Sichtregeln
  D2 und D3 aushebeln.

## Klärung des offenen Punkts

Die Buchstaben gehören zu den Fragen Q1–Q4; je Frage ist
Option A gewählt. Die Kennzeichnungen C1–C4 sind keine
Antwortoptionen, sondern Devil-Gate-Bedingungen mit
jeweils getroffener Entscheidung (siehe D2 bis D5). Die
Entscheidungen D2 bis D5 entsprechen dem PDR-001-Auszug
des Schwesterprojekts `Verteilter-Taschenrechner-Java`.
Die Umsetzung der Entscheidungen steht in
[adr-0002-auth-idp-tls.md](adr-0002-auth-idp-tls.md)
(`TASK-33.4`).

## Referenzen

- `TASK-33`
- `TASK-33.2`
- `TASK-33.3`
- Bus-Antwort `Verteilter-Taschenrechner-Java` vom
  2026-12-14
- [pdr-0001-anonymer-dezimalrechner.md](pdr-0001-anonymer-dezimalrechner.md)
