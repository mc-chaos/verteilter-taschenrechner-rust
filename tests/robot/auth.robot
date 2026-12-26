*** Settings ***
Documentation     Abnahme der Auth-Pflicht (TASK-89, docs/SPECS.md Abschnitt 15):
...               Anmeldung nur ueber die IdP-Seite (FR-01), 401 mit
...               Bearer-Challenge fuer API und OTLP ohne Session (FR-02/FR-04),
...               Health-Ausnahmen (FR-05), Logout und Nutzerwechsel sowie
...               getrennte Historie je Nutzer (FR-06). Laeuft gegen den
...               Compose-Stack unter ROBOT_BASE_URL (Standard
...               https://localhost:8140); Zugangsdaten nur aus der Umgebung.
Resource          resources/auth.resource
Suite Setup       Prepare Auth Suite
Suite Teardown    Clean Up Auth Suite
Test Setup        Open Fresh Browser Context
Test Tags         auth    acceptance

*** Test Cases ***
Login ueber die IdP-Seite ist erfolgreich
    [Documentation]    AC #4: "/" leitet zur IdP-Login-Seite, die Anmeldung als
    ...                user1 ueber das Rauthy-Formular fuehrt zurueck zur WebUI;
    ...                der Rechner ist sichtbar und die Historie ist geladen.
    [Tags]    ac-4    browser
    Login Through Idp    ${USER1_EMAIL}    ${USER1_PASSWORD}
    Get Element States    ${CALCULATOR_FORM}    contains    visible
    Get Url    not contains    /auth/
    Get Attribute    ${RECORDS_BODY}    aria-busy    ==    false

Ohne Anmeldung kein Zugriff auf Rechner und API
    [Documentation]    AC #5 (Browser): ohne Session landet "/" auf der
    ...                IdP-Login-Seite, der Rechner ist nicht sichtbar.
    ...                AC #1-#3 (HTTP): /api/history, /api/calculate und die
    ...                OTLP-Pfade antworten 401 mit Bearer-Challenge;
    ...                /healthz und /api/health bleiben offen (200).
    [Tags]    ac-1    ac-2    ac-3    ac-5    browser    api
    Go To    ${BASE_URL}/
    Idp Login Page Should Be Open
    Get Element Count    ${CALCULATOR_FORM}    ==    0
    Get Without Session Should Be Unauthorized    /api/history
    ${calc_body}=    Create Dictionary    operand_a=1    operator=+    operand_b=1
    Post Without Session Should Be Unauthorized    /api/calculate    ${calc_body}
    ${traces_body}=    Create Dictionary    resourceSpans=@{EMPTY}
    Post Without Session Should Be Unauthorized    /otel/v1/traces    ${traces_body}
    ${metrics_body}=    Create Dictionary    resourceMetrics=@{EMPTY}
    Post Without Session Should Be Unauthorized    /otel/v1/metrics    ${metrics_body}
    ${logs_body}=    Create Dictionary    resourceLogs=@{EMPTY}
    Post Without Session Should Be Unauthorized    /otel/v1/logs    ${logs_body}
    Health Endpoints Should Be Open

Logout beendet die Session
    [Documentation]    AC #6: als user1 angemeldet ist /api/history mit der
    ...                Browser-Session erreichbar (200); nach /auth/logout
    ...                verlangt die Historie erneut eine Anmeldung (401,
    ...                Polling bis 15 s analog tests/e2e/auth.spec.ts).
    [Tags]    ac-6    browser    api
    Login Through Idp    ${USER1_EMAIL}    ${USER1_PASSWORD}
    History With Browser Session Should Be Authorized
    Logout Through Idp
    Wait Until Keyword Succeeds    15 s    1 s    History With Browser Session Should Be Unauthorized

Login als anderer Nutzer nach Logout ist moeglich
    [Documentation]    AC #7: user1 anmelden, abmelden, danach user2 ueber die
    ...                IdP-Seite anmelden; der Rechner ist sichtbar und eine
    ...                Berechnung funktioniert.
    [Tags]    ac-7    browser
    Login Through Idp    ${USER1_EMAIL}    ${USER1_PASSWORD}
    Logout Through Idp
    Login Through Idp    ${USER2_EMAIL}    ${USER2_PASSWORD}
    Get Element States    ${CALCULATOR_FORM}    contains    visible
    Submit Calculation    2    +    3    5

Historie ist je Nutzer getrennt
    [Documentation]    AC #8: user1 rechnet 111 + 222 = 333; user2 sieht weder
    ...                diesen Ausdruck noch dieses Ergebnis und rechnet
    ...                444 × 2 = 888; user1 sieht danach weiter nur die eigene
    ...                Zeile. Trennung mit user1/user2 (admin sieht die Union).
    [Tags]    ac-8    browser
    Login Through Idp    ${USER1_EMAIL}    ${USER1_PASSWORD}
    Submit Calculation    111    +    222    333
    History Should Contain Entry    111 + 222    = 333
    Logout Through Idp
    Login Through Idp    ${USER2_EMAIL}    ${USER2_PASSWORD}
    History Should Not Contain Entry    111 + 222    = 333
    Submit Calculation    444    *    2    888
    History Should Contain Entry    444 × 2    = 888
    History Should Not Contain Entry    111 + 222    = 333
    Logout Through Idp
    Login Through Idp    ${USER1_EMAIL}    ${USER1_PASSWORD}
    History Should Contain Entry    111 + 222    = 333
    History Should Not Contain Entry    444 × 2    = 888