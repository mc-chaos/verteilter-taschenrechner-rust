# Skill-Review-Register

[README.md](../README.md) → [docs/index.md](index.md) →
**skills-review.md**

Dieses Register ist für nachvollziehbare Einzelreviews von Agent-Skills unter
`.agents/skills/` vorgesehen. Die installierte Skill-Liste steht separat in
[suggested_skills.md](suggested_skills.md); Installations- und Ablageregeln
stehen in [AGENTS.md](../AGENTS.md#3-ablage-von-agents-und-agent-skills).

## Registerumfang

Ein Eintrag wird erst ergänzt, wenn Herkunft und Review tatsächlich geprüft
wurden. Ein fehlender Eintrag bedeutet hier nicht automatisch, dass ein Skill
freigegeben oder abgelehnt ist. Dieses Register führt derzeit keine
vollständige Bestandsaufnahme und ersetzt keinen automatisierten Abgleich.

| Skill | Quelle/Commit | Lizenz | Geprüfter Stand | Status | Geprüft am | Befunde oder Einschränkungen |
| --- | --- | --- | --- | --- | --- | --- |

## Prüfpunkte

Bei einem Review sind mindestens folgende Punkte nachvollziehbar zu prüfen:

- Herkunft und Version des Skills, soweit sie aus dem Lockfile hervorgehen;
- Lizenzangaben und vorhandene Lizenzdateien;
- ausführbare Skripte und Anweisungen zu Shell- oder Dateioperationen;
- Zugriffe auf Netzwerk, Secrets und Pfade außerhalb des Projekt-Roots;
- mögliche Konflikte mit den Rollen, Hooks oder Gates dieses Projekts.

Die Prüfung beschreibt Befunde mit Pfad und konkretem Inhalt. Ein Review darf
nicht behaupten, dass alle installierten Skills geprüft wurden, solange das
Register nicht vollständig abgeglichen ist.

## Pflege

`suggested_skills.md` ist die Übersicht installierter Skills, nicht das
Review-Register. Neue oder geänderte Review-Einträge müssen den geprüften Stand
und das Prüfdatum nennen. Der Skill-Bestand und ein möglicher automatisierter
Abgleich werden in TASK-103 behandelt; bis dahin ist kein Prüfskript für dieses
Register dokumentiert.
