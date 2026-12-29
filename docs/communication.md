# Kommunikation und Übergabe

[README.md](../README.md) → [docs/index.md](index.md) →
**communication.md**

Dieses Dokument ordnet die Kommunikationswege im Projekt ein. Verbindliche
Agentenregeln stehen in [AGENTS.md](../AGENTS.md); Arbeitsablauf und
Voten-Ablage sind in [task-management.md](task-management.md) und
[project-start.md](project-start.md) beschrieben.

## Sprache und Nachrichten

Projektkommunikation und Dokumentation sind deutsch; Code-Bezeichner und
Commit-Typen bleiben englisch. Siehe
[principles.md](principles.md#sprache-und-bezeichner).

Nachrichten sollen eine konkrete Aufgabe, Frage oder Entscheidung benennen.
Keine Zugangsdaten, Tokens oder sonstige Secrets in Nachrichten oder
Dokumenten ablegen; Details stehen in [security.md](security.md).

## Agent-Bus

Der Agent-Bus ist eine asynchrone Ablage für Nachrichten zwischen
Orchestrator-Sitzungen und für den Austausch von Dokumenten. Nachrichten
bleiben verfügbar, bis die Ziel-Sitzung sie liest. Der Orchestrator prüft den
Bus zu Beginn jeder Runde und vor dem Rundenende mit `bus_recv`.

Eine Nachricht mit dem Betreff `Ping` wird mit `Pong` und einer kurzen
Erreichbarkeitsbestätigung beantwortet. Ein `Pong` wird nicht beantwortet.

### Bus sparsam nutzen

Nachrichten bleiben kurz und nennen Betreff und Kern. Große Inhalte gehören
als versioniertes Dokument ins Repository; `.bus/` ist Laufzeitzustand und
wird nicht versioniert. Rundrufe werden selten eingesetzt.

### Nachricht an den Menschen

`bus_send` mit `to: "Mensch"` legt die Nachricht unter
`.bus/inbox/Mensch/` ab und sendet zusätzlich eine ntfy-Benachrichtigung.
Ticket-ID und Frage gehören in Betreff oder Text; bei `kind: task` oder
`kind: event` zusätzlich in das Feld `task`. Die Nachricht muss kurz und
entscheidbar sein. Sie enthält keine Secrets, da sie den Rechner verlässt.

### Council

Nach [AGENTS.md](../AGENTS.md) beantwortet der Orchestrator Council-Anfragen
anderer Projekte autonom. Dieser Abschnitt beschreibt nur den Bus-Ablauf:
Ein Council-Rundruf wird mit `bus_send` und `to: "*"` gesendet. Die Antwort
geht an den Fragesteller und trägt den Betreff
`Re: Council <Frage-ID>: ja|nein|enthaltung`.

Weitere verbindliche Regeln zur Bus-Nutzung stehen in
[AGENTS.md](../AGENTS.md).

## Backlog und Prüfvoten

Fragen an den Menschen werden zusätzlich zur Nachricht als Backlog-Task mit
Assignee `Mensch` erfasst. Aufgaben, Abnahmekriterien und Status werden über
die `backlog`-CLI beziehungsweise `scripts/backlog.sh` gepflegt.

Prüfrollen legen ihre Gate-Voten und Nachweise als Kommentar im jeweiligen
Backlog-Task ab. Ein separates Voten-Verzeichnis wird nicht geführt; der
Orchestrator transkribiert keine Voten. Details zur Reihenfolge der Gates
stehen in [project-start.md](project-start.md#gate-kette).

## Kontextverlust und Übergabe

Die verpflichtenden Schritte bei Kontextverlust sowie die Verdichtung nach
abgeschlossenen Epics und Meilensteinen sind in [AGENTS.md](../AGENTS.md)
festgelegt.
Dieses Dokument führt keinen zusätzlichen Übergabemechanismus ein.
