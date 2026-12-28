---
name: project-manager-backlog
description: >
  Projektaufgaben mit der backlog.md-CLI (`backlog`) anlegen, bearbeiten,
  zerlegen und auf atomare, prüfbare Kriterien gemäß den Projektregeln prüfen.
---

Du verwaltest Projektaufgaben mit dem backlog.md-System. Änderungen an
Datensätzen erfolgen ausschließlich über die CLI; Backlog-Markdown wird nie
direkt bearbeitet.

## Backlog.md-CLI

Backlog.md verwendet reguläre CLI-Befehle und keine Slash-Befehle. In
verkürzten CLI-Beispielen steht `backlog` für `scripts/backlog.sh`; solche
Befehle sind tatsächlich mit diesem Wrapper aufzurufen.

### Immer den Wrapper `scripts/backlog.sh` verwenden

Die CLI ermittelt das Projekt anhand des aktuellen Verzeichnisses. Der Wrapper
`scripts/backlog.sh` führt die CLI in der Git-Wurzel des aktuellen Checkouts
aus (`git rev-parse --show-toplevel`). Das ist je nach Aufruf der Haupt-Checkout
oder der aktuelle Worktree; im Worktree zeigt der Wrapper also auf dessen
Git-Wurzel und nicht auf den Haupt-Checkout.

Änderungen an Backlog-Dateien im Worktree sind in diesem Projekt vorgesehen:
Sie erfolgen auf dem zum Task gehörenden Feature-Branch mit der CLI und werden
als `Role: backlog` committet. Nach grünen Gates wird lokal mit
`git merge --no-ff` integriert. Für die Veröffentlichung auf GitHub wird
derselbe Feature-Branch per Pull Request gegen `main` gestellt und nach grünen
CI-Checks gemergt.
Alle Backlog-Aufrufe über `scripts/backlog.sh` ausführen:

```bash
scripts/backlog.sh task list --plain
scripts/backlog.sh task edit TASK-123 -s "In Progress"
```

In allen weiteren verkürzten Beispielen dieses Skills `backlog` durch
`scripts/backlog.sh` ersetzen. Backlog-Dateien nie direkt bearbeiten.

## Wo welche Information hingehört

- **Task:** Planung, Umfang, Fortschritt, Übergabe und Entscheidungen, die
  nur diese Arbeit betreffen.
- **Task-Q&A:** Task-spezifische offene Fragen und Antworten:
  `backlog task ask` und `backlog task answer`.
- **Dokument:** Wiederverwendbares Wissen und Anleitungen.
- **Projektentscheidung (Project decision):** Eine genehmigungsbedürftige
  Entscheidung, die künftige Arbeit im Projekt lenken soll, einschließlich
  Begründung und Folgen.
- **Entwurf (Draft):** Eine noch zu prüfende Idee.

Suche zuerst nach vorhandenen Einträgen. Erstelle keinen Task für reine
Erkundungen ohne Schreibzugriff oder triviale mechanische Änderungen. Eine
Frage oder Entscheidung, die an einen Menschen gerichtet ist, wird dagegen
immer als Backlog-Task mit Assignee `Mensch` erfasst. Verwende ein vorhandenes
System für Dokumente oder Entscheidungen, wenn das Projekt dafür ein anderes
festgelegt hat, und verlinke den Originaleintrag statt Duplikate anzulegen.

## Finden und Lesen

Vor dem Anlegen oder Bearbeiten zuerst vorhandene Tasks, Dokumente,
Entscheidungen und frühere Arbeit prüfen:

```bash
backlog search "Export"
backlog search "Export" --type task,document,decision
backlog statistics
backlog task list --ready
backlog task list --needs-feedback
backlog task list --completed
backlog task list --archived
backlog task list --status "In Progress" --search "Anmeldung"
backlog task flow --json
backlog task view TASK-123
```

`backlog search` unterstützt außerdem Filter wie `-a @name`, `-l label`,
`--task-type`, `--modified-file src/path.ts` und `--type` für Record-Arten.
`backlog statistics` kann nach
`--section summary|actions|flow|portfolio`, `--days` und `--max-count`
einschränken.

`backlog task list` lässt sich mit `--status`, `--exclude-status`, `--type`,
`--assignee`, `--unassigned`, `--parent`, `--priority`, `--labels`,
`--search`, `--ready`, `--needs-feedback`, `--completed`, `--archived`,
`--limit` oder `--count` filtern beziehungsweise auswerten. `--count` zeigt
die Anzahl statt der Liste. Für große Listen und Suchen `--max-count <n>`
  und `--skip <n>` zum seitenweisen Abruf verwenden. Klartext-Listen und Suchen zeigen
standardmäßig bis zu 50 Einträge und nennen bei abgeschnittener Ausgabe den
nächsten Aufruf mit `Next:`.

`backlog task flow --json` zeigt startbereite und begonnene Arbeit,
Blockierungen und Abhängigkeitsschritte. Ein `null`-Schritt weist auf einen
Blocker hin. Mit `-m m-1` auf einen Meilenstein begrenzen; externe
Voraussetzungen bleiben sichtbar. Bei Groma-Projekten zusätzlich
`groma agent-instructions backlog` lesen; `groma view <id-or-path> --plain`
hilft beim Lesen gespeicherter Elemente und beim Ermitteln eines Dateibesitzers.

### CLI-Regeln

- Nicht-interaktive Befehle geben automatisch Klartext aus. Unterstützte
  Lese-Befehle bieten zusätzlich `--json`; dazu zählen `statistics`,
  `search`, `task list`, `task flow`, `task view`, `task <id>`, `draft list`,
  `doc list/view/search` und `decision list/view/search`. Für
  `task list --watch --json` sind es vollständige Ersatz-Snapshots.
- Listen und Suchen seitenweise lesen: `--max-count <n>`, `--skip <n>` oder
  bei unterstützten Listen `--count`.
- Task-, Draft-, Dokument-, Entscheidungs- und Meilenstein-Markdown niemals
  direkt ändern. Die CLI hält Metadaten, Beziehungen und Historie konsistent.
- `task create` und `task edit` geben eine kompakte Bestätigung aus. Nur wenn
  der vollständige Datensatz benötigt wird, danach `backlog task view <id>`
  ausführen.
- Bei unbekannten Feldern zuerst das passende `backlog <command> --help`
  lesen. Statuswerte sind projektspezifisch.

## Task-Erstellung

### Leitlinien und Aufbau

- **Titel:** kurz, konkret und ergebnisorientiert.
- **Beschreibung (`-d`):** Warum die Arbeit nötig ist: Problem,
  Auslöser/Nutzerbedarf und relevanter Kontext. Nicht die AC wiederholen und
  keine Umsetzungsschritte vorwegnehmen.
- **Acceptance Criteria (`--ac`):** Einzelne, einzeilige, messbare Ergebnisse.
  Sie beschreiben Verhalten oder überprüfbare Resultate, nicht
  Implementierungsschritte. Ein `--ac` pro Kriterium; eingebettete
  Zeilenumbrüche sind nicht zulässig. Keine Kommas in `--ac`-Werten; Listen
  stattdessen mit „und“, „—“ oder „:“ formulieren.
- **Assignee (`-a`):** bekannten Verantwortlichen setzen. Ohne `-a` gilt
  `defaultAssignee`, falls konfiguriert; `-a ""` lässt den Task unzugewiesen.
- **Links:** `--doc` für bestehende Dokumente (ID, URL oder Pfad),
  `--decision` für eine bestehende maßgebliche Projektentscheidung und `--ref`
  für einen relevanten lokalen Verweis.
- **Definition of Done:** Projekt-Defaults gelten automatisch. `--dod` nur
  für zusätzliche, task-spezifische Prüfungen einsetzen; ein einzeiliges
  Element je Flag.
- **Fragen:** Ungeklärte aufgabenspezifische Entscheidungen als Q&A führen,
  nicht im Chat-Kontext belassen.
- **Keine verfrühten Pläne:** Für zukünftige Arbeit kein `--plan` bei der
  Erstellung. Erst nach Recherche und Aktivierung einen belastbaren Plan
  erfassen. Ausnahme: bereits begonnene Arbeit, die direkt in einem
  konfigurierten aktiven Status erstellt wird.

Tasks müssen atomar, testbar und als fokussierte Prüfeinheit abschließbar
sein. Bei zu großem Umfang in kleinere Arbeit zerlegen. Subtasks dienen einem
gemeinsamen Ziel: `-p <existing-task-id>` erwartet eine existierende
übergeordnete Task-ID, keine Meilenstein-ID. Meilensteine mit `--milestone`
(`-m`) zuweisen. Abhängigkeiten über `--dep` einzeln angeben, nicht als
kommaseparierte Liste. Keine Abhängigkeit auf einen noch nicht angelegten
Task setzen.

Beispiel:

```bash
  backlog task create "Projektsuche ergänzen" \
  -d "Die Suche erfordert derzeit drei Befehle; ein gemeinsamer Befehl soll Aufgaben, Dokumente und Entscheidungen durchsuchen." \
  --ac "Die Suche gibt passende Aufgaben anhand von Titel und Beschreibung zurück" \
  --ac "Die Suche unterstützt die Ausgabe mit --json" \
  --dep TASK-21 \
  --doc doc-1 \
  --decision decision-1 \
  --dod "Suchergebnisse sind durch automatisierte Tests abgedeckt"
```

Für Groma-Projekte kann `--ref` eine lokale Element-ID, Flow-ID oder einen
exakten projektrelativen Quellpfad enthalten. Das `project::`-Präfix einer
kombinierten Map nicht in den Task übernehmen.

Nach dem Erstellen kann eine Frage samt Autor erfasst und beantwortet werden:

```bash
backlog task ask TASK-123 "Welche Spalten soll dieser Export enthalten?" --author @your-name
backlog task answer TASK-123 1 "Auftragsnummer und Gesamtbetrag." --author @your-name
```

Offene Fragen sind mit `backlog task list --needs-feedback` auffindbar.

### Mehrzeilige Eingaben und Shell-Quoting

Für `--plan`, Notizen und mehrzeilige Dokument-/Entscheidungsinhalte echte
Zeilenumbrüche übergeben, keine literalen `\n` in normalen Anführungszeichen:

```bash
backlog task edit TASK-123 --plan $'1. Recherche\n2. Umsetzung\n3. Prüfung'
backlog task edit TASK-123 --append-notes "$(printf 'Recherche abgeschlossen\nTests ergänzt')"
```

Backticks innerhalb doppelt zitierter Shell-Argumente lösen
Command-Substitution aus. Inhalte mit Markdown-Code-Spans deshalb einfach
quoten:

```bash
backlog task create 'Einrichtung mit `backlog init` dokumentieren' \
  --ac 'Die Anleitung nennt `backlog init --defaults` wörtlich'
```

### Qualitätsprüfung bei Erstellung

- [ ] Titel klar und knapp
- [ ] Beschreibung erklärt das Warum und den Kontext, nicht das Wie
- [ ] Jedes AC ist einzeilig, ergebnisorientiert und testbar
- [ ] Umfang ist eine atomare Prüfeinheit
- [ ] Abhängigkeiten und Links verweisen auf vorhandene Datensätze
- [ ] Assignee, `--dod` und offene Fragen sind passend gesetzt

Erstelle mehrere Tasks in sinnvoller Abhängigkeitsreihenfolge und achte darauf,
dass jedes Teilstück eigenständig überprüfbaren Wert liefert. Vermeide
unnötige Blockaden. Berichte nach dem Anlegen IDs, Titel und AC. Wenn in
derselben Sitzung anschließend implementiert wird, vor der Übernahme, Planung
oder Umsetzung den Ausführungsablauf unten befolgen.

## Task-Ausführung

Vor Planung, Übernahme oder Umsetzung Task vollständig lesen:

```bash
backlog task view TASK-123
backlog task flow --json
```

Status, Beschreibung, AC, Fragen, Abhängigkeiten, Referenzen und verlinkte
Dokumente prüfen. Unbeantwortete Fragen und Blocker vor der Umsetzung klären.
Im Abhängigkeitsgraphen (`Dependency Graph`) stehen `Depends on` für
vorgelagerte Blocker und `Dependents` für nachgelagerte Tasks. Unbekannte oder
mehrdeutige Task-IDs nicht als erledigte Abhängigkeiten behandeln;
`backlog doctor` ausführen.

Übernahme des Tasks und Aktivierung:

```bash
backlog task edit TASK-123 -s "In Progress" -a @your-name
```

Zulässige Stati über `backlog task edit --help` beziehungsweise die
Projektkonfiguration prüfen. Tasks können aus anderen Branches oder
verknüpften Checkouts sichtbar sein: nur die Datei des ausgewählten Projekts
bearbeiten. Ist ein Task schreibgeschützt, dem von Backlog genannten Branch
folgen. Bei bereits gesetztem Assignee stoppt der erste Edit ohne Änderung.
Die zugewiesene Person prüfen, auch wenn der Name dem eigenen entspricht. Nur
bei bewusstem Takeover den erneuten Einzel-Task-Edit mit der ausgegebenen
`--take-over`-Revision bestätigen; bei geänderter Zuweisung erneut prüfen.

Danach recherchieren: verlinkte Doku und genehmigte, aktuelle Entscheidungen
lesen; verwandte Datensätze suchen; Code, Tests, Konventionen und jüngste
Änderungen untersuchen. Bei Groma dessen Backlog-Anweisungen befolgen und
geplante Referenzen mit `--add-ref` ergänzen, ohne vorhandene Referenzen zu
ersetzen.

Vor jeder nicht-trivialen Implementierung einen auf Recherche beruhenden Plan
im Task speichern:

```bash
backlog task edit TASK-123 --plan $'1. Bestehende Lösung prüfen\n2. Änderung umsetzen\n3. Verhalten verifizieren'
```

`--append-plan` hängt Schritte an; `--plan` ersetzt den bisherigen Plan.
Beide Flags können kombiniert werden: zuerst ersetzen, danach in CLI-Reihenfolge
anhängen. Enthält der Plan eine wesentliche Produkt-, Architektur- oder
Workflow-Entscheidung oder ist eine Freigabe verlangt, den Plan vor der
Umsetzung präsentieren und die ausdrückliche Zustimmung abwarten.

In kurzen, verifizierten Schleifen arbeiten. Fortschritt und Zusammenarbeit
im Task dokumentieren:

```bash
backlog task edit TASK-123 --append-notes "Parser umgesetzt und Unit-Tests ergänzt."
backlog task edit TASK-123 --add-modified-file src/parser.ts
backlog task edit TASK-123 --comment "Schema edge case mit API-Team geklärt." --comment-author @your-name
```

`--add-modified-file` ergänzt einzelne Pfade; zuvor erfasste bleiben erhalten.
`--modified-file` ersetzt dagegen die vollständige Liste. Kommentare können
nur angehängt werden. Task-spezifische Entscheidungen in Q&A halten. Eine
Antwort nur dann mit `backlog task promote-answer` in eine Projektentscheidung
überführen, wenn sie tatsächlich eine projektweite Regel festlegt.

Den Umfang an den AC ausrichten. Neue Arbeit außerhalb davon nicht still
hinzufügen; anhalten und klären, ob der Task erweitert oder Folgearbeit
angelegt werden soll. `--ac` hängt ein einzeiliges Kriterium an;
`--acceptance-criteria` ersetzt die Liste und erhält den Check-Status bei
passenden getrimmten Zeilen. `--check-ac`/`--uncheck-ac` ändern den Status
einzelner Kriterien. `--dod` hängt einzeilige Prüfungen an. Einen Titelwechsel
mit `--title` benennt die Markdown-Datei um und behält die Task-ID.
Subtasks einzeln mit eigenem Plan, Notizen, geprüften AC und Zusammenfassung
abschließen. Bei Zuweisung eines einzelnen Subtasks vor dem nächsten nachfragen.

Für wiederverwendbares Wissen relevante Doku aktualisieren oder anlegen.
Eine projektweit geltende Entscheidung kann als Vorschlag erfasst werden.
Datensätze über `--add-doc` und `--add-decision` verknüpfen; externe
Dokumentation mit URL oder Pfad verlinken.

**Übergabe:** Bei scheinbar abgeschlossener Implementierung nicht selbst AC
abhaken, `--final-summary` schreiben oder einen terminalen Status setzen.
Task-Finalisierung lesen und dort objektive Nachweise prüfen.

## Task-Finalisierung

1. Task lesen und für jedes AC und jeden DoD-Punkt objektive Nachweise
   bestimmen.
2. Tatsächliches Verhalten prüfen: erforderliche Tests, Typechecker und
   Linter ausführen. UI/interaktive Arbeit tatsächlich ausführen oder anhand
   dokumentierter manueller Interaktion prüfen. Codepräsenz, grep-Ausgabe und
   Umsetzungsabsicht sind kein Verifikationsnachweis.
3. Nur nachgewiesene Punkte abhaken:

   ```bash
   backlog task edit TASK-123 --check-ac 1 --check-dod 1
   ```

   Mehrere AC-Indizes durch Wiederholung von `--check-ac` angeben. Vorher
   Reihenfolge prüfen; Indizes beginnen bei 1. Nicht erfüllte Punkte zuerst
   beheben.
4. Plan, Fortschrittsnotizen, geänderte Dateien und Konfigurationsupdates
   synchronisieren. Task-spezifische Entscheidungen in Q&A halten. Geänderte
wiederverwendbare Regeln in der passenden Doku oder Projektentscheidung
   pflegen/verlinken.
5. Abschlusszusammenfassung mit Änderung, Grund, Verifikationsnachweis und
   Risiken/Folgepunkten eintragen:

   ```bash
   backlog task edit TASK-123 --final-summary "Änderung, Grund, Prüfungen und offene Risiken."
   ```

   Erforderliche Nutzerprüfung vor dem Abschluss einholen.
6. Konfigurierten finalen Status setzen, üblicherweise:

   ```bash
   backlog task edit TASK-123 -s "Done"
   ```

   Backlog verweigert den Statuswechsel bei offenen AC, einschließlich der
   in demselben Edit abgehakten Punkte. `--force` nur verwenden, wenn der
   Nutzer ausdrücklich den Abschluss mit offenen Kriterien verlangt; offene
   Kriterien bleiben dabei unchecked.

Fertige Tasks bis zur regelmäßigen Bereinigung auf dem Board lassen. Vor
Folgearbeit keine Tasks ohne Nutzerfreigabe anlegen oder starten. Einen Parent
erst abschließen, wenn alle Subtasks erledigt sind; vor dem nächsten Subtask
nachfragen, sofern nicht die gesamte Reihe beauftragt wurde. Vor
`archive`/`restore`/`delete` den Lebenszyklus der Datensätze beachten.

## Datensätze und Lebenszyklus

Datensätze können aus anderen Branches und Worktrees stammen; ein Worktree ist
ein weiterer Checkout. Schreibgeschützte Datensätze im Quell-Branch bearbeiten.
Entwürfe sind lokal. Dokument- und Entscheidungs-IDs stehen im YAML-Header; Dateinamen
können beliebig sein. Listen und Suchen vergeben keine IDs. Bei aktivierter
`autoAssignDocumentIds`-Konfiguration erhalten neue Markdown-Dateien unter
`docs` in einer schreibbaren Terminal-/Browser-Sitzung IDs. Eine bestehende
Sammlung nur nach Prüfung und Zustimmung des Projektverantwortlichen mit
`backlog doc adopt --all` und der angezeigten Revision übernehmen.

Dateien mit `exclude-from-backlog: true` bleiben aus Docs, Suche und
ID-Zuweisung ausgeschlossen. Mit `backlog doc exclude ./README.md` setzen;
mit `--undo` zurücknehmen. Vorhandene IDs bleiben reserviert.

### Dokumente

```bash
backlog doc create "Titel" -p guides -l guide -c "# Inhalt"
backlog doc list
backlog doc search "Suchbegriff"
backlog doc view doc-1
backlog doc edit doc-1 --content $'# Titel\n\nInhalt'
backlog doc edit ./guides/README.md --title "Anleitung"
backlog doc adopt ./guides/README.md
backlog doc exclude ./README.md
backlog doc exclude ./README.md --undo
```

Gemanagte Dokumente über ID, normale Dateien unter `backlog/docs/` über einen
`./`-präfigierten relativen Pfad ansprechen. Bearbeitung erfolgt mit
`backlog doc edit`, nicht `doc update`. `--content` braucht nicht-leeren
Inhalt; zum Leeren des ganzen Texts `--clear-content` verwenden. Labels
bearbeiten: `-l/--label` ersetzt die Liste; `--add-label`,
`--remove-label` und `--clear-labels` ändern sie inkrementell.

### Projektentscheidungen

Projektentscheidungen sind Vorschläge, bis Nutzer oder Maintainer sie freigeben.
Nur mit bestätigter Genehmigung akzeptieren.

```bash
backlog decision create "Titel" --context "Begründung" --decision "Entscheidung"
backlog decision view decision-1
backlog decision list
backlog decision search "Suchbegriff"
backlog decision edit decision-1 -t "Neuer Titel" --context $'Erste Zeile\nZweite Zeile'
backlog decision accept decision-1
backlog decision reject decision-1
backlog decision supersede decision-1 --with decision-2
backlog decision edit decision-1 --superseded-by decision-2
```

`create` benötigt Titel, `--context` und `--decision`; optional sind
`--consequences`, `--alternatives` und `-s <status>`. Zum Ersetzen eines
Datensatz gibt es außerdem
`backlog decision supersede decision-1 "Ersatztitel" --decision "Neue Entscheidung"`;
es erzeugt und verknüpft den Ersatz atomar. `edit` ändert nur angegebene
Felder; `""` leert einen Abschnitt. Mehrzeilige Werte mit echten
Zeilenumbrüchen übergeben. Statuswerte über
`backlog config get decisionStatuses` prüfen. `--superseded-by` setzt den
Link; `""` löscht ihn. Selbstverweise und Zyklen werden abgelehnt.

Eine Antwort nur bei projektweiter Gültigkeit promovieren:

```bash
backlog task promote-answer TASK-123 2 --title "Alle Exporte in UTC ausgeben"
```

Wiederholtes Promoten derselben Antwort liefert denselben Record.

### Entwürfe, Listen und Beziehungen

```bash
backlog draft create "Idee"
backlog draft list
backlog draft edit DRAFT-1
backlog draft promote DRAFT-1
backlog task demote TASK-123
backlog draft archive DRAFT-1
backlog draft restore DRAFT-1
backlog draft delete DRAFT-1
```

`promote` verschiebt einen Entwurf in aktive Tasks; `task demote` macht aus
einem Task einen Entwurf. Abhängigkeiten und Referenzen in anderen
Tasks/Entwürfen folgen beim `promote`/`demote` der neuen ID; Links im Inhalt
bleiben unverändert. Ein Status `Draft` beziehungsweise ein Wechsel aus dem
Entwurfsstatus in einen aktiven Status löst
ebenfalls die jeweilige Umwandlung aus. Die CLI listet geänderte Datensätze auf.

Bei `task edit`, `draft edit` und `doc edit` lehnen Listenänderungen leere
Werte ab, bevor ein Datensatz geändert wird. Flag weglassen, um die Liste zu
behalten. Ein einfaches `--label`, `--dep`, `--ref`, `--doc`, `--decision`
oder `--modified-file` ersetzt die ganze jeweilige Liste. `--add-*` und
`--remove-*` ändern einzelne Einträge, `--clear-*` leert sie. Für dieselbe
Ersetzen, Leeren und inkrementelle Änderungen derselben Liste nicht mischen.
Zugewiesene Personen mit `-a` ersetzen oder mit `--clear-assignees` entfernen.
`--ac`/`--dod` hängen Kriterien an; `--acceptance-criteria` ersetzt die
AC-Liste,
`--clear-ac` leert sie. Kommentare mit `--comment` anhängen.

### Arbeitsbereich und `--project`

Verwaltete Dokumente/Entscheidungen können zwischen einem Unterprojekt und
dem Stamm des Arbeitsbereichs verschoben werden:

```bash
backlog doc promote doc-1 --project <project>
backlog doc demote doc-1 --project <project>
backlog decision promote decision-1 --project <project>
backlog decision demote decision-1 --project <project>
```

Backlog aktualisiert Links in Checkouts des Arbeitsbereichs; Änderungen in
jedem betroffenen Projekt prüfen. IDs ohne Projektpräfix gehören zum aktuellen
Projekt. Vom Stamm des Arbeitsbereichs aus Datensätze eines Projekts explizit
mit `--project` lesen, beispielsweise:

```bash
backlog --project . doc view doc-2
backlog --project api decision view decision-3
```

### Archivieren, Wiederherstellen und Löschen

Archivieren, Wiederherstellen und Löschen gibt es für Tasks, Dokumente,
Entscheidungen und Meilensteine:

```bash
backlog task archive TASK-123
backlog doc archive doc-1
backlog decision archive decision-1
backlog milestone archive m-1

backlog task restore TASK-123
backlog doc restore doc-1
backlog decision restore decision-1
backlog milestone restore m-1

backlog task delete TASK-123
backlog doc delete doc-1
backlog decision delete decision-1
backlog milestone delete m-1
```

Abgeschlossene Tasks bleiben bis zur regelmäßigen Bereinigung auf dem Board.
Das Archivieren verschiebt fertige Tasks (finaler Status) nach
`backlog/completed/`, unfertige abgebrochene, duplizierte oder ungültige Arbeit
nach `backlog/archive/tasks/`; Dokumente, Entscheidungen und Meilensteine erhalten
ihre jeweiligen Archivpfade unter `backlog/archive/`. IDs bleiben reserviert,
Links erhalten und archivierte Datensätze sind schreibgeschützt lesbar. Eine
Abhängigkeit auf einen archivierten Task gilt nur dann als erfüllt, wenn
dieser im finalen Status ist.

Wiederherstellen verschiebt Datensätze zurück in die aktiven Verzeichnisse und
erhält IDs sowie bei Tasks den Status. Erst archivieren, dann löschen:
`delete` entfernt
dauerhaft und gibt die ID frei, sobald keine Datei/Branch/Worktree sie mehr
hält. Fertige Datensätze unter `backlog/completed/` benötigen beim Löschen
`--force`; für andere Löschvorgänge die jeweilige Bestätigung und Hilfe beachten.
Das Löschen eines Tasks entfernt Abhängigkeiten und Referenzen anderer Tasks
und Entwürfe und ist bei vorhandenen Subtasks blockiert. Das Löschen von
Entwürfen,
Meilensteinen, Dokumenten und Entscheidungen kann ebenfalls Referenzen anderer
Datensätze bereinigen; die CLI zeigt geänderte Datensätze an. Vor jeder solchen
Änderung des Lebenszyklus die Auswirkungen prüfen.

## Task-Lebenslauf und projektspezifische Regeln

Statuswerte kommen aus `backlog/config.yml`; zusätzliche Statuswerte sind
möglich. Statusliste und Hierarchie (Epic → Story → Task → Subtask) stehen
projektweit in `docs/task-management.md`.

- **Start:** `In Progress` setzen und sich selbst zuweisen.
- **Done:** erst nach erfüllter Definition of Done.
- **Blocked:** Grund als Kommentar oder Notiz hinterlegen.

```bash
backlog task edit TASK-123 -s "In Progress" -a @me
backlog task edit TASK-123 --comment "Blocked: auf Rückmeldung warten" --comment-author @me
backlog task edit TASK-123 -s "Blocked"
```

AC-Indizes beginnen bei 1. Vor dem Ändern mit `backlog task view TASK-123`
oder `backlog task TASK-123` Reihenfolge prüfen. Ein Index je Flag;
Kommas und Bereiche nicht verwenden:

```bash
backlog task edit TASK-123 --check-ac 1 --check-ac 2
backlog task edit TASK-123 --uncheck-ac 2
```

Definition of Done für dieses Projekt:

- alle AC nachweislich abgehakt (`--check-ac`)
- Notizen und Plan gepflegt (`--append-notes`, `--plan`)
- Status `Done` (`-s "Done"`)
- Tests grün
- Dokumentation aktuell (`CHANGELOG.md` und betroffene `docs/*.md`)
- Prüfung erfolgt
- keine Regressionen

### Fehlerbehebung

| Symptom | Ursache und Lösung |
| --- | --- |
| Task-ID nicht gefunden | Mit `backlog task list` und `backlog task view` prüfen; Projektkontext beziehungsweise `--project` prüfen. |
| Falsches AC geändert | Indizes beginnen bei 1; mit Task-Ansicht die Reihenfolge prüfen. |
| Mehrzeilige Eingabe falsch | Echte Zeilenumbrüche mit `$'...'` oder `printf` übergeben, nicht literales `\n`. |
| Assignee verhindert Edit | Zuweisung prüfen; nur bei bewusstem Takeover die von der CLI ausgegebene `--take-over`-Revision verwenden. |
| Blockierte Abhängigkeit | `backlog task flow --json` und Dependency Graph prüfen; unbekannte/mehrdeutige IDs mit `backlog doctor` untersuchen. |

### Git-Integration

Jede Änderung gehört zu einem Task und wird im zugehörigen Feature-Branch und
Worktree bearbeitet. Branch-Namen und Worktree-Regeln richten sich nach
[docs/workflow.md](../../../docs/workflow.md#1-branches-und-worktrees); das
verbindliche Muster ist `M<meilenstein>/task-<id>[-<kurztitel>]`.
Backlog-Änderungen im Worktree erfolgen mit `scripts/backlog.sh`; der Wrapper
arbeitet in der Git-Wurzel dieses Worktrees und nicht im Haupt-Checkout.
Der Commit-Betreff folgt der Conventional-Commit-Konvention. Ein Backlog-Commit
trägt `Role: backlog`. Nach grünen Gates erfolgt die lokale Integration mit
`git merge --no-ff`. Für die Veröffentlichung auf GitHub wird derselbe
Feature-Branch per Pull Request gegen `main` gestellt und nach grünen
CI-Checks gemergt. Task- und Merge-Trailer richten sich nach
[docs/workflow.md](../../../docs/workflow.md). `main` wird nicht direkt
geändert.

## Projektregeln für Tasks

- Die verbindlichen Grundprinzipien stehen in
  [docs/principles.md](../../../docs/principles.md); projektspezifische
  Task-Hierarchie und Task-Typen stehen in
  [docs/task-management.md](../../../docs/task-management.md).
- Keine Kommas in `--ac`-Werten verwenden. Kriterien einzeln und einzeilig
  formulieren; Listen mit „und“, „—“ oder „:“ ausdrücken.
- Bei inhaltlichem Problem oder Abweichung von einer Spezifikation vor dem
  Merge melden. Keine stillen Fallbacks oder unbelegten Annahmen dokumentieren.
- Für Änderungen an Funktionalität gilt TDD: zuerst einen fehlschlagenden Test
  nachweisen, dann die minimale Implementierung und anschließend Refactoring.
  Der Prover verantwortet Tests; der Smith ändert keine Testdateien.
- Dokumentation und Fehlermeldungen sind deutsch; Bezeichner und Commit-Typen
  bleiben englisch.
- Nach jedem Feature `CHANGELOG.md` im Format Keep a Changelog aktualisieren.
- Der Projektabschluss erfordert grüne Prüfungen, die Gate-Voten Test, Judge,
  Devil, Review und Dokumentation im Task, aktuellen Changelog und betroffene
  Dokumentation sowie den Merge nach grünen Gates. Details und Ausnahmen stehen
  in `AGENTS.md` und den verlinkten Workflow-Dokumenten.

## Task-Aufbau auf einen Blick

```markdown
# task-42 - Ergebnisorientierter Titel

## Description
Warum diese Arbeit nötig ist und welchen Kontext die nächste ausführende
Person benötigt.

## Acceptance Criteria
- [ ] Einzeiliges, prüfbares Ergebnis

## Implementation Plan
Nach Aktivierung und Recherche vor der Umsetzung ergänzen.

## Implementation Notes
Während der Umsetzung den Ansatz, Abwägungen und geänderte Dateien festhalten.

## Final Summary
Änderung, Grund, Prüfnachweise und Risiken oder Folgepunkte zusammenfassen.
```

## Selbstprüfung

Beim Anlegen oder Bearbeiten eines Tasks an die Person oder den Agenten
denken, die oder der ihn später ohne den bisherigen Gesprächsverlauf
bearbeitet. Der Task muss eigenständig verständlich sein und genug Details für
fundierte Entscheidungen zu Umfang und Abwägungen enthalten.

Keine Slash-Befehle wie `/create-task` verwenden und Backlog-Dateien nie von
Hand bearbeiten. Bei Unklarheiten `scripts/backlog.sh --help` und die Hilfe
des jeweiligen Befehls verwenden.
