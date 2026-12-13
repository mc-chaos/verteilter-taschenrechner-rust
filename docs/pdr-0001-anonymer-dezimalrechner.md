# PDR-0001: Anonymer Dezimaltaschenrechner ohne Konten

[README.md](../README.md) → [docs/index.md](index.md) →
**pdr-0001-anonymer-dezimalrechner.md**

Vorlage: [templates/pdr.md](templates/pdr.md). Dieses Dokument
hält die bestätigte Produktentscheidung aus
[PROJECT.md](PROJECT.md) und [SPECS.md](SPECS.md) fest.

- **Status:** akzeptiert (Ist-Zustand)
- **Datum:** 2026-12-13
- **Autor:** `governance`, Task `TASK-11.4.1`
- **Auslösender Task:** `TASK-11.4.1`

## Produktkontext

Das Projekt ist ein Referenz- und Testprojekt für verteilte
Systeme, Spec-Driven Development und TDD
([PROJECT.md](PROJECT.md#zweck)). Fachlich braucht es einen
kleinen, vollständig prüfbaren Rechenauftrag als roten Faden
durch alle Dienste, statt eines Produkts mit Konten und
Mandanten.

## Nutzer und Nutzung

Anonyme Nutzer bedienen die WebUI: zwei Operanden und ein
Operator werden gesendet, das Ergebnis wird angezeigt, und
die zehn letzten Berechnungen erscheinen im Verlauf. Es gibt
keine Anmeldung und keine personenbezogenen Konten
([SPECS.md](SPECS.md#1-zweck-umfang-und-ziele)).

## Optionen

- Binäre Gleitkomma-Arithmetik (`f64`) wie in vielen
  Taschenrechnern üblich.
- Dezimalarithmetik mit fester Präzision und Rundung.
- Benutzerkonten mit je eigenem, privatem Verlauf.
- Freie Formelausdrücke statt genau einer binären Operation.

## Auswahl

- Dezimalrechnung im Domänenkern `calc-core`: Operanden als
  numerische Strings, Bereich ±10¹², höchstens zehn
  Nachkommastellen, interne Präzision 60, Division rundet
  einmal auf zehn Stellen mit `ROUND_HALF_UP`
  ([SPECS.md](SPECS.md#2-zahlenvertrag-und-zeitstempel)).
- Genau die Operatoren `+`, `-`, `*`, `/`; Division durch
  Null wird abgelehnt und erzeugt keinen Eintrag.
- Kein Konto: Der Verlauf sind die global letzten zehn
  Berechnungen aus PostgreSQL
  (`created_at DESC, id DESC`).
- Ausgabe in Festkomma ohne wissenschaftliche Notation,
  negative Null wird zu `0` normalisiert.

## Begründung

Dezimalarithmetik macht das Kernbeispiel `0.1 + 0.2 = 0.3`
exakt und als Testkriterium prüfbar; binäres Gleitkomma
würde Rundungsartefakte in den Vertrag tragen. Der Verzicht
auf Konten hält den Rechenweg Ende-zu-Ende beobachtbar und
vermeidet Authentifizierung, die für den Projektzweck kein
Ziel ist ([PROJECT.md](PROJECT.md#ziele-und-scope)).

## Konsequenzen

- REST-Antwort und Verlaufseintrag derselben
  `calculation_id` müssen zeichengetreu übereinstimmen;
  das ist ein Erfolgskriterium in
  [PROJECT.md](PROJECT.md#erfolgskriterien).
- Abgewiesene Eingaben erzeugen keinen Datenbankeintrag.
- Mandantenfähigkeit, Konten und freie Formeln sind
  Nicht-Ziele; eine spätere Einführung wäre eine neue
  Produktentscheidung mit Spec-Delta.
- Der Verlauf ist für alle anonymen Nutzer gemeinsam
  sichtbar; das ist im Ist-Zustand so festgelegt und in
  [threat-model.md](threat-model.md) als Grenze benannt.
