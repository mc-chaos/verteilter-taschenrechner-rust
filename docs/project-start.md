# Projektstart und Gates

[README.md](../README.md) → [docs/index.md](index.md) →
**project-start.md**

Rückverweis: [AGENTS.md](../AGENTS.md).

## Startpunkt

Jede Änderung nach einmaligem Bootstrap-Anlegen von Milestone und Tasks gehört
zu einem Task **und** Feature-Branch **und** Worktree. Die Bootstrap-Ausnahme sowie
Branch-Muster stehen in [workflow.md](workflow.md).

M1 ist das Walking Skeleton: ein dünner, lokal startbarer End-to-End-Schnitt
durch die vorgesehenen Komponenten, bevor weitere Breite und Tiefe ergänzt
werden. Ein genauer M1-Termin ist nicht festgelegt.

## GitHub-Repoeinstellungen

Stand 2026-12-29: Das Repository `mc-chaos/verteilter-taschenrechner-rust`
ist öffentlich; Standardbranch ist `main`. Die Beschreibung lautet
„Verteilter Taschenrechner (Rust)“. Die Topics sind `calculator`,
`distributed-systems`, `opentelemetry`, `podman`, `rust` und `tdd`.
Das Wiki ist deaktiviert. Branches werden nach dem Merge gelöscht
(`delete_branch_on_merge` ist aktiv).

Für `main` ist Branch Protection aktiv. Änderungen erfordern einen Pull
Request, aber keine Reviews. Force-Pushes und Löschen sind gesperrt; die
Regeln gelten auch für Administratoren. Die Auflösung von Unterhaltungen vor
dem Merge ist erforderlich. Required Status Checks sind konfiguriert; ihre
Namen werden mit der CI gepflegt und hier nicht als feste Liste geführt.

Geprüft am 2026-12-29 mit den GitHub-CLI-Abfragen:

```bash
gh repo view
gh api repos/mc-chaos/verteilter-taschenrechner-rust/branches/main/protection
```

## Milestones

siehe auch [Task-Management](task-management.md)

Milestone-Kennungen folgen `M<Zahl>` und bei Bedarf `M<Zahl>.<Zahl>`, zum
Beispiel `M1` oder `M1.1`. Zulässige Statuswerte sind `geplant`, `aktiv`,
`abgeschlossen` und `abgebrochen`.

Ab Projektstart gehört jeder Branch und Worktree genau zu einem Task und folgt
dem [Branch-Muster](workflow.md#1-branches-und-worktrees). Die Milestone-Tabelle
steht in [PROJECT.md](PROJECT.md#milestones); sie wird hier nicht dupliziert.

Ein Milestone ist abgeschlossen, wenn alle zugeordneten Tasks abgeschlossen,
die Gate-Nachweise verlinkt, die Milestone-Metriken erfasst und eine
Retrospektive durchgeführt sind.

Vor dem Start jedes neuen Meilensteins muss der lokale `main` mit
`origin/main` synchronisiert sein. Der verpflichtende Prüfpunkt und die
Synchronisierungsschritte stehen im [Git-Workflow](workflow.md).

## Entscheidungen und Spezifikationsänderungen

Architektur- oder Produktentscheidungen mit Alternativen werden als ADR
festgehalten: Kontext, Optionen, Auswahl, Begründung, Konsequenzen, Datum,
Autor und auslösende Task-ID.

Eine Änderung am Fachvertrag braucht ein Spec-Delta mit bisherigem Wortlaut,
vollständigem neuen Wortlaut, Grund sowie Auswirkungen auf Schnittstellen und
Tests. Stille Neufassungen sind ein Befund.

## Gate-Kette

Reihenfolge: **Test → Judge → Devil → Review → Dokumentation → Merge.**

1. **Test — Validator:** führt die vorgeschriebenen Prüfungen aus und
    hinterlegt Befehle, Exit-Codes und Ausgabe. Prüft nicht selbst die
    Abnahmekriterien.
2. **Judge — Skill `judge`:** prüft Task-Abnahmekriterien und Nachweise, nicht
    die Codequalität. Der Skill ist unter
    `.agents/skills/judge/SKILL.md` vorhanden.
3. **Devil — Gegenposition:** vor der Umsetzung versucht `skeptic` (falls
    verfügbar), den Vorschlag zu widerlegen; sonst übernimmt `paladin` diese
    Prüfung. Nach Umsetzung übernimmt `paladin` die Gegenposition.
4. **Review — `paladin`:** prüft die fertige Änderung mit der Review-Methode.
5. **Dokumentation — `chronicler`:** bringt nach grünem Review
    `CHANGELOG.md`, `README.md` und die betroffenen `docs/*.md` auf den
    Stand.
6. **Merge — `fast-generic`:** führt nach grünen Gates und abgeschlossener
    Dokumentation den lokalen `git merge --no-ff` aus. Die
    Veröffentlichung nach GitHub erfolgt per Feature-Branch und
    Pull Request gegen `main` (Remote `upstream`), nie per
    Direkt-Push auf `main`.

Alle Prüfvoten müssen vor Merge vorliegen und grün sein. Voten werden von der
Prüfrolle selbst als Backlog-Kommentar abgelegt; der Orchestrator transkribiert
sie nicht. Lange Nachweise stehen im Backlog-Task
(Kommentare); ein Verzeichnis `docs/nachweise/` existiert
im Repository nicht.

## Parallele Lanes und gemeinsame Gate-Ketten

Lanes einer Welle dürfen parallel arbeiten, wenn ihre Schreibbereiche
disjunkt sind. Eine gemeinsame Gate-Kette für mehrere Tasks ist zulässig, wenn
alle beteiligten Tasks dieselbe Basis und Toolchain sowie disjunkte
Schreibbereiche haben.

Die Begründung für eine gemeinsame Wellen-Gate-Kette schreibt `fast-generic`
beim Merge der Welle in die beteiligten Tasks. Der Orchestrator darf den
Backlog pflegen und Task-Status setzen; die fachlichen Angaben zur Arbeit
verantwortet weiterhin die jeweilige Lane. Voten anderer Rollen formuliert oder
transkribiert der Orchestrator nicht. Fehlt die Begründung, gilt die Gate-Kette
je Task.

Vor dem Start einer Lane lässt der Orchestrator `fast-generic` den Index-Zustand
mit `git status` prüfen. Die freigegebenen Backlog- und Shell-Befehle sowie die
Grenzen der Host-Schranke stehen in
[workflow.md](workflow.md#7-schreibhoheit-der-rollen).

Auch bei einer gemeinsamen Gate-Kette gilt die Reihenfolge Test vor Judge.
Devil und Review dürfen parallel zu Test und Judge laufen; die Dokumentation
folgt nach dem Review und vor dem Merge.

## Prüfer ohne Backlog-Zugriff

Hat ein Prüfer keinen eigenen Zugriff auf die Backlog-Werkzeuge, lässt er den
erforderlichen `backlog`-Aufruf durch `fast-generic` ausführen. `fast-generic`
legt das Votum mit dem Namen der Prüfrolle als Autor ab und nennt im Kommentar,
dass der CLI-Aufruf durch `fast-generic` erfolgte. Der Orchestrator schreibt
oder transkribiert kein Votum.

## Reihenfolge und Rückgabe

Judge läuft nach dem Test-Gate, damit Testnachweise vorliegen. Devil und Review
können parallel zu anderen Prüfungen laufen, sofern ihre Prüfmethode dieselbe
Basis zulässt. Dokumentation folgt nach dem Review und vor dem Merge; der
`chronicler` bringt `CHANGELOG.md`, `README.md` und die betroffenen
`docs/*.md` auf den Stand. Merge wartet auf alle Gate-Voten.

Ein `fail` benennt Datei, Zeile und konkreten Mangel. Nach höchstens drei
Durchläufen pro Gate wird ein ungelöster Task blockiert. Derselbe Fehler in
zwei Tasks löst eine Retro aus.

Prüfende Agenten antworten dem Orchestrator mit höchstens 150 Wörtern:
Verdikt, offene Auflagen mit `Datei:Zeile` und Pfad der angelegten
Nachweisdatei. Die Begründung für das einzelne Prüfvotum gehört in den
Task-Kommentar der Prüfrolle; sie ist nicht die Begründung für eine gemeinsame
Wellen-Gate-Kette.

## Task-Abschluss und Nachweise

Vor dem Merge:

1. Abnahmekriterien erfüllt und belegt.
2. Roter Test und dessen Fehler vor Implementierung nachgewiesen.
3. Pflichtprüfungen und relevante Tests grün.
4. Test-, Judge-, Devil-, Review- und Dokumentations-Voten liegen vor und
   sind grün.
5. Dokumentation im selben Task aktualisiert.
6. Keine offenen hoch priorisierten Security-Befunde.

Nach dem Merge auf `main` werden Merge-Ergebnis und Nachweise geprüft,
Worktree/Branch aufgeräumt und der Task abgeschlossen. Die verbindliche
Definition of Done steht in [AGENTS.md](../AGENTS.md).

## Projekt-Dokumenation und Anweisungen

Unter `docs/` stehen **alle** Anweisungen, Projekt-Vorschriften und
Handlungs-Schritte. Lies alle Dokumente aus dem Verzeichnis und erzeuge
dir einen Überblick zu diesem Projekt!
