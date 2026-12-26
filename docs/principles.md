# Grundprinzipien

[README.md](../README.md) → [docs/index.md](index.md) → **principles.md**

Verbindliche Prinzipien für Agenten und Mitwirkende.
Rückverweis: [AGENTS.md](../AGENTS.md).

## Grundhaltung

- **KISS:** Die einfachste Lösung, die den Vertrag erfüllt, gewinnt.
- **DRY:** Gemeinsame Domänenlogik lebt in `crates/calc-core`, nicht
  dupliziert in Frontend und Backend.
- **SOLID:** Kleine Module mit klaren, expliziten Schnittstellen.
- **TDD:** RED → GREEN → Refactor. Jede fachliche Regel hat einen Test.
- **Spec vor Code:** Erst Spezifikation, dann Vertrag, Test und Implementierung.
- **Keine stillen Fallbacks:** Fehler werden explizit behandelt, nicht
  verschluckt oder kaschiert.
- **Keine Annahmen über das Ziel:** Fehlende Informationen werden als
  `nicht festgelegt` dokumentiert und nicht erfunden.

## Fachliche Verträge

- Operanden sind endliche Dezimalzahlen im Bereich `[-1e12, 1e12]` mit
  höchstens zehn Nachkommastellen.
- Eigener Dezimaltyp hält Mantisse und Skala; Berechnung mit 60 signifikanten
  Stellen.
- Ergebnisquantisierung: zehn Nachkommastellen mit `ROUND_HALF_UP`.
- Ausgabe ist Festkomma, ohne wissenschaftliche Notation und ohne
  überflüssige Endnullen. Negative Null wird `"0"`.
- Division durch Null ist verboten; Null ist sonst zulässig.
- Abgewiesene Eingaben erzeugen keinen Datenbankeintrag.
- Backend-gRPC-Aufrufe verwenden `typ=at+jwt` und `aud=backend`; die maximale
  Nachrichtengröße beträgt 64 KiB.

Details stehen in [SPECS.md](SPECS.md).

## Sprache und Bezeichner

Fehlermeldungen, Projektdokumentation und Kommunikation sind deutsch.
Bezeichner in Code und Commit-Typen sind englisch. Fehlermeldungen sollen
präzise die betroffene Eingabe oder Abhängigkeit benennen.

## Nachvollziehbarkeit und Rollentrennung

Jede Änderung gehört zu einem Task und hat einen prüfbaren Nachweis. Tasks,
Dokumentation und Quellen verweisen nachvollziehbar aufeinander. Wer
implementiert, schwächt keine Tests ab; wer prüft, ist nicht Autor der
geprüften Änderung. Jede Rolle schreibt ausschließlich in ihren Bereich aus
[workflow.md](workflow.md#7-schreibhoheit-der-rollen).

## Selbstgeschlossenheit

Dateien, Caches, temporäre Daten und Git-Worktrees liegen unterhalb der
Git-Wurzel. Es gibt keinen Zugriff auf System-Temp oder Verzeichnisse außerhalb
des Projektbaums. Werkzeuge und Rust-Toolchain laufen projektlokal bzw. im
vorgesehenen Container.

## Gate-Manipulation

Unzulässig sind Tests lockern oder überspringen, Schwellen ohne Entscheidung
ändern, fremde Nachweise wiederverwenden, Hooks ohne ausdrückliche Anweisung
umgehen, Voten behaupten oder selbst den Task-Status setzen. Ein solcher
Befund stoppt die Arbeit und wird eskaliert.
