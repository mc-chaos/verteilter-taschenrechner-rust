# Testautomatisierung mit Robot Framework (ATDD)

[README](../README.md) → [docs/index.md](index.md) → **robotframework-atdd.md**

Dieses Dokument beschreibt den vorhandenen Robot-Framework-Bestand und
ordnet ihn in **Acceptance Test Driven Development (ATDD)** ein. Die
ausführbare Authentifizierungs-Suite liegt unter `tests/robot/`; sie testet
den aktuellen Compose-Stack und ist keine separate Demo-Anwendung.

## Idee (ATDD)

1. Akzeptanzkriterium fachlich formulieren.
2. Akzeptanztest als lesbares Robot-Szenario schreiben (zuerst rot).
3. Minimale Implementierung bauen, bis der Test grün ist.
4. Refactoren, Tests grün halten.

## Vorhandene Auth-Suite

- `tests/robot/auth.robot` — fünf Browser-Akzeptanztests für Login,
  Logout, Nutzerwechsel, getrennte Historie sowie anonyme Zugriffe.
- `tests/robot/resources/auth.resource` — gemeinsame Browser- und
  API-Keywords, Umgebungsvariablen und Suite-Vorbereitung.
- `tests/robot/requirements.txt` — gepinnte Robot-Framework-,
  Browser- und Requests-Abhängigkeiten.
- `scripts/run-robot.sh` — baut den Compose-Stack mit Rauthy-Bootstrap
  auf, startet die Suite und räumt danach den Stack ab.

Die Suite verwendet die Browser Library und RequestsLibrary. Sie meldet
Browser über die Rauthy-IdP-Seite an und prüft API-Antworten ohne Session.
Passwörter werden als Secret-Variablen behandelt und mit `Fill Secret`
eingegeben. Die Details zu Abdeckung, Voraussetzungen und Abgrenzung zu
anderen Tests stehen in [testing.md](testing.md).

## Ausführen

Auf dem Host ausführen:

```bash
bash scripts/run-robot.sh
```

Der Runner installiert die Python-Abhängigkeiten und Chromium projektlokal.
Mit `--keep-up` bleiben Stack und Volumes nach dem Lauf stehen. Die
Zugangsdaten stammen aus `config/local-secrets.conf`; fehlen Pflichtwerte,
schlägt der Lauf fehl.

## Editor-Unterstützung

Der optionale Language Server `robotframework-lsp` ist nicht Teil der
Testabhängigkeiten. Bezugsquelle und Aufruf stehen in [tools.md](tools.md);
die Einbindung in `opencode.jsonc` beschreibt [lsp.md](lsp.md).

## ATDD-Einordnung

ATDD formuliert Akzeptanzkriterien vor der Umsetzung als ausführbare
Szenarien. Die vorhandene Suite ist eine Integration gegen den laufenden
Stack; ihre Existenz belegt nicht, dass jeder Test zuerst rot geschrieben
wurde. Die projektweite Teststrategie und Nachweisregeln stehen in
[testing.md](testing.md).
