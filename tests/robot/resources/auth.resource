*** Settings ***
Documentation     Wiederverwendbare Keywords der Auth-Abnahme (TASK-89,
...               docs/SPECS.md Abschnitt 15). Login/Logout laufen ausschliesslich
...               ueber die Rauthy-IdP-Seite; API-Aufrufe ohne Session nutzen
...               RequestsLibrary. Zugangsdaten kommen nur aus der Umgebung
...               (config/local-secrets.conf, vom Runner exportiert). Rollen,
...               Testnutzer und OIDC-Clients richtet der Runner vor dem
...               Suite-Lauf ein (scripts/stack-up.sh --bootstrap); die Suite
...               prueft nur Login/401/Logout/Userwechsel/History-Trennung und
...               startet keine Infrastruktur.
Library           Browser
Library           RequestsLibrary
Library           OperatingSystem
Library           Collections
Library           String

*** Variables ***
# Env-Vertrag des Runners (scripts/run-robot.sh): ROBOT_BASE_URL, ROBOT_CA_CERT
# und die vier RAUTHY_USER1_*/RAUTHY_USER2_*-Werte (admin nutzt kein Test).
# Die Zugangsdaten werden im Suite Setup geladen (Load Credentials From
# Environment); Passwoerter als Secret-Variablen, damit sie nicht in Logs
# erscheinen. Fehlende Pflichtwerte brechen dort rot ab, kein stiller Skip.
${BASE_URL}           %{ROBOT_BASE_URL=https://localhost:8140}
${CA_CERT}            %{ROBOT_CA_CERT=}

${AUTHORIZE_PATH}     /auth/v1/oidc/authorize
# Rauthy zeigt zuerst nur das E-Mail-Feld; das Passwortfeld erscheint erst
# nach dem Klick auf "Login". Selektoren wie tests/e2e/auth-support.ts,
# jeweils erstes Match (nth=0), weil die Seite mehrere Kandidaten enthaelt.
${EMAIL_INPUT}        css=input[type="email"], input[name="email"], input[name="username"], #email >> nth=0
${PASSWORD_INPUT}     css=input[type="password"]:not([hidden]) >> nth=0
${LOGIN_BUTTON}       css=button:has-text("Login"), button[type="submit"], input[type="submit"] >> nth=0
${CALCULATOR_FORM}    id=calculator-form
${RECORDS_BODY}       id=records-body
${CALCULATE_BTN}      id=calculate-btn
${RECORDS_ROWS}       css=#records-body li.record-row

*** Keywords ***
Prepare Auth Suite
    [Documentation]    Pflichtwerte pruefen, Zugangsdaten laden,
    ...                TLS-Verifikation aufloesen, Browser und anonyme
    ...                API-Session bereitstellen. Den IdP (Rollen, Nutzer,
    ...                Clients) hat der Runner bereits gebootstrappt.
    Validate Required Environment
    Load Credentials From Environment
    Resolve Tls Verification
    Normalize Base Url
    Open Auth Browser
    Create Anonymous Api Session

Clean Up Auth Suite
    [Documentation]    API-Sessions und Browser schliessen.
    Delete All Sessions
    Close Browser    ALL

Validate Required Environment
    [Documentation]    Bricht rot ab, wenn ein Pflichtwert fehlt oder leer ist.
    ...                Benoetigt werden nur user1/user2 (admin nutzt kein Test).
    ...                Die Pruefung loggt nur Variablennamen, keine Werte.
    @{required}=    Create List
    ...    RAUTHY_USER1_EMAIL    RAUTHY_USER1_PASSWORD
    ...    RAUTHY_USER2_EMAIL    RAUTHY_USER2_PASSWORD
    ${missing}=    Evaluate    [n for n in $required if not os.environ.get(n, "").strip()]    modules=os
    IF    $missing
        ${names}=    Evaluate    ", ".join($missing)
        Fail    Pflichtwerte fuer die Auth-Abnahme fehlen: ${names}. Werte aus config/local-secrets.conf exportieren.
    END

Load Credentials From Environment
    [Documentation]    Liest die Zugangsdaten von user1/user2 ausschliesslich aus
    ...                der Umgebung (vom Runner aus config/local-secrets.conf
    ...                exportiert). Passwoerter werden als Secret-Variablen
    ...                (RF 7.4+) angelegt: Robot Framework maskiert sie in Logs,
    ...                Fill Secret fuellet sie ohne Klartext-Log. Admin wird nicht
    ...                benoetigt.
    VAR    ${USER1_EMAIL}    %{RAUTHY_USER1_EMAIL=}    scope=SUITE
    ${pw}=    Evaluate    robot.utils.Secret(os.environ.get("RAUTHY_USER1_PASSWORD", "").strip())    modules=os,robot.utils
    VAR    ${USER1_PASSWORD}    ${pw}    scope=SUITE
    VAR    ${USER2_EMAIL}    %{RAUTHY_USER2_EMAIL=}    scope=SUITE
    ${pw}=    Evaluate    robot.utils.Secret(os.environ.get("RAUTHY_USER2_PASSWORD", "").strip())    modules=os,robot.utils
    VAR    ${USER2_PASSWORD}    ${pw}    scope=SUITE

Resolve Tls Verification
    [Documentation]    RequestsLibrary verifiziert mit der Dev-CA, wenn
    ...                ROBOT_CA_CERT gesetzt ist; sonst mit dem System-Default.
    ...                Der Browserkontext ignoriert TLS-Fehler wie
    ...                tests/e2e/playwright.config.ts (ignoreHTTPSErrors).
    IF    $CA_CERT
        File Should Exist    ${CA_CERT}    ROBOT_CA_CERT verweist auf keine Datei: ${CA_CERT}
        VAR    ${VERIFY}    ${CA_CERT}    scope=SUITE
    ELSE
        VAR    ${VERIFY}    ${True}    scope=SUITE
    END

Normalize Base Url
    [Documentation]    Entfernt einen abschliessenden Slash aus ROBOT_BASE_URL.
    ${base}=    Evaluate    $BASE_URL.rstrip("/")
    VAR    ${BASE_URL}    ${base}    scope=SUITE

Open Auth Browser
    [Documentation]    Ein Browser fuer die Suite; jeder Test bekommt einen
    ...                frischen Kontext (Test Setup), damit keine Session
    ...                zwischen Tests leckt.
    New Browser    chromium    headless=True
    Set Retry Assertions For    30 seconds

Open Fresh Browser Context
    [Documentation]    Test Setup: frischer Kontext ohne Cookies und eine Seite.
    New Context    ignoreHTTPSErrors=True    viewport={'width': 1280, 'height': 900}
    New Page    about:blank

Create Anonymous Api Session
    [Documentation]    HTTP-Session ohne Zugangsdaten fuer die 401-Pruefungen.
    Create Session    anon    ${BASE_URL}    verify=${VERIFY}

Idp Login Page Should Be Open
    [Documentation]    Belegt die IdP-Login-Seite ueber Authorize-URL und
    ...                sichtbares E-Mail-Feld (nicht ueber das Passwortfeld).
    ...                Ohne E-Mail-Feld wird der Seiteninhalt genannt, damit
    ...                eine IdP-Fehlerseite (z. B. fehlender Client) nicht als
    ...                blosser Timeout erscheint.
    Get Url    contains    ${AUTHORIZE_PATH}
    ${field_visible}=    Run Keyword And Return Status
    ...    Wait For Elements State    ${EMAIL_INPUT}    visible    timeout=30 s
    IF    not ${field_visible}
        ${page_text}=    Get Text    body
        Fail    Die IdP-Login-Seite zeigt kein E-Mail-Feld. Seiteninhalt: ${page_text}
    END

Login Through Idp
    [Documentation]    Meldet den Browser ueber die Rauthy-Login-Seite an und
    ...                wartet, bis die WebUI mit geladener Historie bereit ist.
    ...                Das Passwort ist eine Secret-Variable und wird per
    ...                Fill Secret gefuellt: kein Klartext in den Logs.
    [Arguments]    ${email}    ${password: Secret}
    Go To    ${BASE_URL}/
    Idp Login Page Should Be Open
    # Die Rauthy-Seite ist eine Svelte-App: der Login-Button wird erst nach
    # der Hydration durch ein input-Ereignis aktiv. Erneut fuellen, bis der
    # Button aktiv ist (analog expect.toPass in tests/e2e/auth-support.ts).
    # Rauthy begrenzt die Anfragen pro IP; unter Last antworten die App-Chunks
    # mit 429 und die Hydration bleibt aus. Dann hilft nur Neuladen nach einer
    # Pause, in der das Limit-Fenster abklingt (kein stiller Skip: ohne aktiven
    # Button scheitert der Login hart).
    ${hydrated}=    Run Keyword And Return Status
    ...    Wait Until Keyword Succeeds    120 s    30 s    Hydrated Login Form    ${email}
    IF    not ${hydrated}
        ${source}=    Get Page Source
        Create File    ${OUTPUT_DIR}/login-stall-source.html    ${source}
        ${console}=    Get Console Log
        ${errors}=    Get Page Errors
        Fail    Der Login-Button blieb dauerhaft deaktiviert (Hydration oder Rauthy-Rate-Limit). Konsole: ${console} Seitenfehler: ${errors} HTML: ${OUTPUT_DIR}/login-stall-source.html
    END
    Click    ${LOGIN_BUTTON}
    Wait For Elements State    ${PASSWORD_INPUT}    visible    timeout=30 s
    Fill Secret    ${PASSWORD_INPUT}    $password
    # Die Historie laedt nur mit gueltiger Session; die Antwort beweist, dass
    # der Callback eine Session gesetzt hat und das Neuladen abgeschlossen ist.
    ${history}=    Promise To    Wait For Response    **/api/history    timeout=30 s
    Click    ${LOGIN_BUTTON}
    ${response}=    Wait For    ${history}
    Response Status Should Be 200    ${response}    Login: /api/history
    Wait For Elements State    ${CALCULATOR_FORM}    visible    timeout=30 s
    Get Url    not contains    /auth/
    Get Attribute    ${RECORDS_BODY}    aria-busy    ==    false

Hydrated Login Form
    [Documentation]    Ein Versuch, die Login-Seite hydrated zu bekommen:
    ...                E-Mail fuellen und auf den aktiven Button warten.
    ...                Bleibt der Button deaktiviert (z. B. weil Rauthy die
    ...                App-Chunks mit 429 abgewiesen hat), wird die Seite neu
    ...                geladen und erneut versucht. Der aeussere Retry laesst
    ...                zwischen den Versuchen 30 s ohne Anfragen verstreichen.
    [Arguments]    ${email}
    ${ready}=    Run Keyword And Return Status
    ...    Wait Until Keyword Succeeds    8 s    1 s    Email Input Enables Login Button    ${email}
    IF    ${ready}    RETURN
    Reload
    Idp Login Page Should Be Open
    Wait Until Keyword Succeeds    8 s    1 s    Email Input Enables Login Button    ${email}

Email Input Enables Login Button
    [Documentation]    Ein Versuch der Hydration-Schleife: E-Mail fuellen und
    ...                pruefen, ob der Login-Button aktiv ist.
    [Arguments]    ${email}
    Fill Text    ${EMAIL_INPUT}    ${email}
    ${states}=    Get Element States    ${LOGIN_BUTTON}
    Should Contain    ${states}    enabled

Logout Through Idp
    [Documentation]    /auth/logout loescht die BFF-Session und leitet zum
    ...                RP-initiierten Logout des IdP; danach landet der Browser
    ...                wieder auf der IdP-Login-Seite (post_logout_redirect_uri
    ...                "/" -> /auth/login -> authorize). Das sichtbare
    ...                E-Mail-Feld belegt, dass keine IdP-Session mehr besteht.
    Go To    ${BASE_URL}/auth/logout
    Idp Login Page Should Be Open

Submit Calculation
    [Documentation]    Fuehrt eine Berechnung aus und wartet, bis Antwort,
    ...                Button-Freigabe und Verlaufs-Neuladen abgeschlossen sind
    ...                (analog submitCalculation in tests/e2e/support.ts).
    [Arguments]    ${operand_a}    ${operator}    ${operand_b}    ${expected_result}
    Fill Text    id=operand-a    ${operand_a}
    Select Options By    id=operator    value    ${operator}
    Fill Text    id=operand-b    ${operand_b}
    ${calculated}=    Promise To    Wait For Response    **/api/calculate    timeout=30 s
    Click    ${CALCULATE_BTN}
    ${response}=    Wait For    ${calculated}
    Response Status Should Be 200    ${response}    Submit Calculation: /api/calculate
    Get Element States    ${CALCULATE_BTN}    contains    enabled
    Get Attribute    ${RECORDS_BODY}    aria-busy    ==    false
    Get Text    id=current-result    ==    ${expected_result}

Response Status Should Be 200
    [Documentation]    Hartes 200-Statement fuer eine Browser-Antwort (TASK-98).
    ...                Bei Abweichung werden Status, URL und Antwort-Body
    ...                geloggt und der Assertion mitgegeben, damit ein 502 nicht
    ...                als nackte Zahl im Log steht. Keine Wiederholung und
    ...                keine Lockerung der Pruefung.
    [Arguments]    ${response}    ${label}
    ${status}=    Set Variable    ${response}[status]
    ${message}=    Set Variable    ${label}: HTTP-Status ${status} statt 200
    IF    ${status} != 200
        ${url}=    Set Variable    ${response}[url]
        ${body}=    Response Body For Diagnostics    ${response}
        ${message}=    Set Variable    ${label}: HTTP-Status ${status} statt 200. URL: ${url} Body: ${body}
        Log    ${message}    level=ERROR
    END
    Should Be Equal As Integers    ${status}    200    ${message}

Response Body For Diagnostics
    [Documentation]    Liest den Antwort-Body fuer die Fehlerdiagnose. Ist er
    ...                nicht lesbar, wird das im Text benannt, damit die Diagnose
    ...                die eigentliche Assertion nicht ueberdeckt (kein stiller
    ...                Fallback).
    [Arguments]    ${response}
    ${readable}=    Run Keyword And Return Status    Should Not Be Equal    ${response}[body]    ${None}
    IF    not ${readable}
        RETURN    <Antwort-Body nicht lesbar>
    END
    RETURN    ${response}[body]

History Should Contain Entry
    [Documentation]    Erwartet eine Zeile mit exakt diesem Ausdruck und
    ...                Ergebnis (Operatorsymbole +, −, ×, ÷ gemaess WebUI).
    [Arguments]    ${expression}    ${result}
    ${selector}=    Set Variable    ${RECORDS_ROWS}:has(.record-expression:text-is("${expression}")):has(.record-result:text-is("${result}"))
    Get Element Count    ${selector}    >=    1

History Should Not Contain Entry
    [Documentation]    Erwartet weder eine Zeile mit diesem Ausdruck noch eine
    ...                Zeile mit diesem Ergebnis. Aufrufer muss vorher das
    ...                Ende des Historien-Ladens abwarten (aria-busy=false).
    [Arguments]    ${expression}    ${result}
    ${expr_selector}=    Set Variable    ${RECORDS_ROWS}:has(.record-expression:text-is("${expression}"))
    ${result_selector}=    Set Variable    ${RECORDS_ROWS}:has(.record-result:text-is("${result}"))
    Get Element Count    ${expr_selector}    ==    0
    Get Element Count    ${result_selector}    ==    0

Get Without Session Should Be Unauthorized
    [Documentation]    GET ohne Session: 401 mit Bearer-Challenge und Detail.
    [Arguments]    ${path}
    ${resp}=    GET On Session    anon    ${path}    expected_status=401
    Unauthorized Challenge Should Be Present    ${resp}

Post Without Session Should Be Unauthorized
    [Documentation]    POST mit JSON-Rumpf ohne Session: 401 mit Bearer-Challenge.
    [Arguments]    ${path}    ${body}
    ${resp}=    POST On Session    anon    ${path}    json=${body}    expected_status=401
    Unauthorized Challenge Should Be Present    ${resp}

Unauthorized Challenge Should Be Present
    [Documentation]    WWW-Authenticate beginnt mit "Bearer ", der JSON-Rumpf
    ...                traegt eine nicht-leere detail-Meldung.
    [Arguments]    ${resp}
    Should Match Regexp    ${resp.headers}[WWW-Authenticate]    ^Bearer\\s
    ${detail}=    Set Variable    ${resp.json()}[detail]
    Should Be True    isinstance($detail, str) and len($detail) > 0

Health Endpoints Should Be Open
    [Documentation]    /healthz und /api/health antworten ohne Session mit 200.
    ${liveness}=    GET On Session    anon    /healthz
    Should Be Equal    ${liveness.text.strip()}    ok
    ${health}=    GET On Session    anon    /api/health
    Should Be True    $health.json()['status'] in ('ok', 'degraded')

Cookie Header From Browser
    [Documentation]    Cookie-Header aus den Cookies des aktuellen
    ...                Browserkontexts (BFF-Session ist HttpOnly, aber per
    ...                Playwright-API lesbar). Ohne Cookies liefert das
    ...                Keyword eine leere Liste; daraus wird ein leerer Header.
    ${cookies}=    Get Cookies    string
    ${header}=    Evaluate    $cookies if isinstance($cookies, str) else ""
    RETURN    ${header}

History With Browser Session Should Be Authorized
    [Documentation]    GET /api/history mit den Cookies des Browserkontexts: 200.
    ${header}=    Cookie Header From Browser
    ${headers}=    Create Dictionary    Cookie=${header}
    ${resp}=    GET    ${BASE_URL}/api/history    headers=${headers}    verify=${VERIFY}
    Should Be True    isinstance($resp.json()['items'], list)

History With Browser Session Should Be Unauthorized
    [Documentation]    GET /api/history mit den aktuellen Browser-Cookies: 401.
    ...                Nach dem Logout ist das Session-Cookie geloescht.
    ${header}=    Cookie Header From Browser
    ${headers}=    Create Dictionary    Cookie=${header}
    ${resp}=    GET    ${BASE_URL}/api/history    headers=${headers}    verify=${VERIFY}    expected_status=401
    Unauthorized Challenge Should Be Present    ${resp}