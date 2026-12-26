---
id: TASK-57.1.2
title: SOAP- und WSDL-Vertrag pruefen
status: Done
assignee: []
created_date: '2026-12-17 20:37'
updated_date: '2026-12-17 21:07'
labels: []
dependencies: []
references:
  - docs/SPECS.md
parent_task_id: TASK-57.1
type: task
ordinal: 173000
---

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Envelope und Namespace und SOAPAction und Faults und Limits sind geprueft
- [x] #2 DOCTYPE- und Entity-Abwehr ist durch einen Testfall belegt
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: explorer
created: 2026-12-17 21:07
---
Read-only-Pruefung des SOAP-/WSDL-Vertrags (SPECS.md Abschnitt 4) gegen calc-core soap.rs, backend server.rs, soap_client.rs und die Tests.
Envelope/Namespace: Konstanten exakt (soap.rs:17-19), Test soap_protocol.rs:82-90.
SOAPAction: Konstante (soap.rs:21), in Anfuehrungszeichen gesendet (soap_client.rs:59), Backend prueft bewusst nicht (SPECS Abschnitt 4).
Faults/HTTP: 400 Client, 503 Server, woertliche faultstrings (server.rs:159-174, 289-291), Tests backend_contract.rs:918-1024.
Limit: 64 KiB im Parser (soap.rs:114-116) und Router (server.rs:248-257); exakte Grenze durch Test bestaetigt (soap_protocol.rs:441-459).
Parser-Sicherheit: DOCTYPE in Request und Response abgewiesen (soap.rs:143, 338); nur numerische Zeichenreferenzen und vordefinierte Entities (soap.rs:557-569); Tests soap_protocol.rs:182-202, 464-470, 629-651.
WSDL: build_wsdl (soap.rs:491-555) mit allen Markern; Tests backend_contract.rs:1029-1050, soap_protocol.rs:345-375.
Keine Befunde.
AC1 und AC2 erfuellt.
---
<!-- COMMENTS:END -->
