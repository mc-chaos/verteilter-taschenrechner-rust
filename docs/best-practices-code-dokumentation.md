# Best Practices für Source-Code-Dokumentation

[README.md](../README.md) → [docs/index.md](index.md) →
**best-practices-code-dokumentation.md**

Diese Empfehlungen betreffen Kommentare und Rust-Dokumentationskommentare
direkt am Code. Sie ergänzen [principles.md](principles.md) und ersetzen weder
die verbindliche [Spezifikation](SPECS.md) noch die projektspezifische
[Qualitätssicherung](quality.md).

## Öffentliche Rust-Schnittstellen

Dokumentiere bei öffentlichen Modulen, Typen und Funktionen den Vertrag, den
ein Aufrufer benötigt:

- Zweck und fachliche Bedeutung.
- Vorbedingungen und zulässige Werte, soweit sie nicht bereits eindeutig aus
  Typen oder Namen hervorgehen.
- Rückgabewert und beobachtbare Nebenwirkungen.
- Fehlerfälle und die Bedeutung der zurückgegebenen Fehler.
- Relevante Grenzen, etwa Größenlimits, Timeouts oder Aufrufreihenfolge.

Rust verwendet `///` für Elemente und `//!` für Modul- oder Crate-Einleitungen.
Beispiele sollten kurz sein und einen realistischen Aufruf zeigen. Wo ein
Beispiel als Doctest geeignet ist, soll es ausführbar bleiben; nicht
ausführbare Beispiele müssen als solche gekennzeichnet sein.

## Kommentare für Wartung

Kommentare sollen zusätzliche Information liefern, nicht den Code nacherzählen.
Erkläre insbesondere:

- fachliche Invarianten und nicht offensichtliche Randfälle;
- warum ein ungewöhnlicher Algorithmus oder eine Einschränkung nötig ist;
- bekannte externe Abhängigkeiten oder Workarounds und deren Ablösebedingung.

Bei Änderungen an Code oder Verhalten müssen Kommentare mitgeprüft werden.
Veraltete Erklärungen sind irreführender als fehlende Kommentare.

## Abgrenzung und Prüfstatus

Code-nahe Dokumentation beschreibt die Nutzung oder Wartung einer
Schnittstelle. Verbindliche fachliche Regeln und Architekturentscheidungen
gehören in die zugehörigen Dokumente unter `docs/` und werden von dort aus
verlinkt.

Die Pflichtprüfungen in [quality.md](quality.md) enthalten derzeit keinen
gesonderten rustdoc- oder Dokumentations-Lint-Gate. Diese Empfehlungen
behaupten daher keine automatisierte Vollständigkeitsprüfung.
