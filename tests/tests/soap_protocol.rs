//! TASK-15: SOAP-1.1-Protokoll in `calc_core::soap`.
//!
//! Roter Test gegen den API-Vertrag aus dem Task (Orchestrator-Entscheidung):
//! Konstanten, `parse_submit_request`, `SoapError` mit deutscher Meldung und
//! `fault_code()`, `build_submit_response`, `build_soap_fault`, `build_wsdl`.
//! Fehlertexte werden wörtlich über `Display` verglichen; XML-Ausgaben
//! leichtgewichtig über `contains`.
//!
//! Bewusst keine `unwrap`/`unwrap_err` auf `Result<_, SoapError>` und kein
//! `assert_eq` auf `SoapFaultCode`: Der Vertrag garantiert weder `Debug`
//! noch `PartialEq`. Die XML-Bausteine nutzen literale Namespaces, damit ein
//! falscher Konstantenwert nicht still durch die Parser-Tests rutscht.
//!
//! Ergänzung aus dem Devil-Gate: exakte Byte-Grenze (65536/65537), DOCTYPE
//! ohne Entity-Nutzung, Expandierung numerischer Zeichenreferenzen,
//! Strukturstrenge (Namespace-Qualifizierung, Duplikate, Reihenfolge,
//! Zusatzkinder, mehrfache Requests, leere Felder), UTF-8-BOM, leere und
//! Nur-Whitespace-Eingaben sowie Abweisung von SOAP-1.2-Envelopes.

use calc_core::soap::{
    build_soap_fault, build_submit_response, build_wsdl, parse_submit_request,
    parse_submit_response, SoapError, SoapFaultCode, SubmitCalculationRequest,
    SOAP_ENVELOPE_NAMESPACE, SOAP_NAMESPACE, SOAP_REQUEST_LIMIT_BYTES,
};

const ENV_NS: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const CALC_NS: &str = "urn:verteilter-taschenrechner:soap:v1";
const UUID: &str = "123e4567-e89b-12d3-a456-426614174000";

/// Ein gültiger Request muss parsebar sein. Ein Fehler bricht den Test mit
/// Meldung ab (kein stilles Fallback).
fn parse_ok(label: &str, xml: &str) -> SubmitCalculationRequest {
    match parse_submit_request(xml.as_bytes()) {
        Ok(request) => request,
        Err(err) => panic!("{label} hätte gültig sein müssen: {err}"),
    }
}

/// Ein ungültiger Request muss mit exakt der erwarteten Meldung abgelehnt
/// werden. Ein Ok ist ein Fehler; die Meldung wird über `Display` verglichen.
fn parse_err(label: &str, xml: &str, expected_message: &str) -> SoapError {
    match parse_submit_request(xml.as_bytes()) {
        Err(err) => {
            assert_eq!(
                err.to_string(),
                expected_message,
                "Fehlermeldung für {label}"
            );
            err
        }
        Ok(_) => panic!("{label} hätte abgelehnt werden müssen"),
    }
}

fn envelope(body: &str) -> String {
    format!(
        "<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>{body}</soapenv:Body></soapenv:Envelope>"
    )
}

fn submit_element(fields: &str) -> String {
    format!(
        "<calc:SubmitCalculationRequest xmlns:calc=\"{CALC_NS}\">{fields}</calc:SubmitCalculationRequest>"
    )
}

fn field(name: &str, value: &str) -> String {
    format!("<calc:{name}>{value}</calc:{name}>")
}

fn valid_request_xml() -> String {
    envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0.1"),
        field("operator", "+"),
        field("operand_b", "0.2"),
    )))
}

/// Die Konstanten des Vertrags haben exakt die vereinbarten Werte.
#[test]
fn contract_constants_have_the_agreed_values() {
    assert_eq!(SOAP_REQUEST_LIMIT_BYTES, 65536usize);
    assert_eq!(SOAP_NAMESPACE, "urn:verteilter-taschenrechner:soap:v1");
    assert_eq!(
        SOAP_ENVELOPE_NAMESPACE,
        "http://schemas.xmlsoap.org/soap/envelope/"
    );
}

/// Fall 1: Gültiger SOAP-1.1-Request liefert alle vier Felder unverfälscht.
#[test]
fn valid_request_parses_all_four_fields() {
    let request = parse_ok("gültiger SubmitCalculationRequest", &valid_request_xml());
    assert_eq!(request.calculation_id, UUID);
    assert_eq!(request.operand_a, "0.1");
    assert_eq!(request.operator, "+");
    assert_eq!(request.operand_b, "0.2");
}

/// Fall 2: Wurzel im falschen Namespace ist kein SOAP-1.1-Envelope.
#[test]
fn wrong_root_namespace_is_rejected_with_exact_message() {
    const MESSAGE: &str = "Das Wurzelelement ist kein SOAP-1.1-Envelope.";
    let xml = "<soapenv:Envelope xmlns:soapenv=\"http://example.com/not-soap\">\
               <soapenv:Body/></soapenv:Envelope>";
    parse_err("Envelope im falschen Namespace", xml, MESSAGE);

    let unqualified = "<Envelope><Body/></Envelope>";
    parse_err("Envelope ohne Namespace", unqualified, MESSAGE);
}

/// Fall 3: Envelope ohne Body wird mit wörtlicher Meldung abgelehnt.
#[test]
fn envelope_without_body_is_rejected_with_exact_message() {
    let xml = format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"/>");
    parse_err(
        "Envelope ohne Body",
        &xml,
        "Der SOAP-Envelope enthält keinen Body.",
    );
}

/// Fall 4: Body ohne SubmitCalculationRequest wird mit wörtlicher Meldung
/// abgelehnt.
#[test]
fn body_without_submit_request_is_rejected_with_exact_message() {
    let xml = envelope(&format!(
        "<calc:SomethingElse xmlns:calc=\"{CALC_NS}\"/>"
    ));
    parse_err(
        "Body ohne SubmitCalculationRequest",
        &xml,
        "SOAP-Body enthält keinen SubmitCalculationRequest.",
    );
}

/// Fall 5: Fehlendes Pflichtfeld operand_b wird benannt, nicht verschluckt.
#[test]
fn missing_operand_b_is_rejected_with_exact_message() {
    let fields = format!(
        "{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0.1"),
        field("operator", "+"),
    );
    let xml = envelope(&submit_element(&fields));
    parse_err(
        "Request ohne operand_b",
        &xml,
        "Pflichtfeld 'operand_b' fehlt im SOAP-Request.",
    );
}

/// Fall 6: calculation_id muss eine gültige UUID sein.
#[test]
fn invalid_uuid_is_rejected_with_exact_message() {
    let xml = envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", "keine-uuid"),
        field("operand_a", "0.1"),
        field("operator", "+"),
        field("operand_b", "0.2"),
    )));
    parse_err(
        "Request mit ungültiger UUID",
        &xml,
        "calculation_id ist keine gültige UUID.",
    );
}

/// Fall 7: Nicht wohlgeformtes XML wird mit wörtlicher Meldung abgelehnt.
#[test]
fn malformed_xml_is_rejected_with_exact_message() {
    const MESSAGE: &str =
        "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
    let xml = format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>");
    parse_err("unvollständiges XML", &xml, MESSAGE);
}

/// Fall 8: DOCTYPE mit interner Entity-Definition und Entity-Referenz im
/// Body wird aus Sicherheitsgründen abgewiesen (XXE-Schutz, AGENTS.md §2).
#[test]
fn doctype_with_entity_is_rejected_with_exact_message() {
    const MESSAGE: &str =
        "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
    let fields = format!(
        "{}{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0.1"),
        field("operator", "+"),
        field("operand_b", "&eingeschleust;"),
    );
    let xml = format!(
        "<?xml version=\"1.0\"?>\
         <!DOCTYPE soapenv:Envelope [<!ENTITY eingeschleust \"0.2\">]>\
         <soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>{}</soapenv:Body></soapenv:Envelope>",
        submit_element(&fields)
    );
    parse_err("DOCTYPE mit interner Entity", &xml, MESSAGE);
}

/// Fall 9: Ein Request über 64 KiB wird mit wörtlicher Meldung abgelehnt,
/// auch wenn er sonst gültig wäre (aufgeblähter Kommentar).
#[test]
fn oversized_request_is_rejected_with_exact_message() {
    let padding = format!("<!--{}-->", "x".repeat(70_000));
    let xml = format!(
        "<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\">{padding}<soapenv:Body>{}</soapenv:Body></soapenv:Envelope>",
        submit_element(&format!(
            "{}{}{}{}",
            field("calculation_id", UUID),
            field("operand_a", "0.1"),
            field("operator", "+"),
            field("operand_b", "0.2"),
        ))
    );
    assert!(
        xml.len() > SOAP_REQUEST_LIMIT_BYTES,
        "Testeingabe muss das Limit überschreiten"
    );
    parse_err(
        "Request über 64 KiB",
        &xml,
        "Der SOAP-Request überschreitet das erlaubte Größenlimit von 64 KiB.",
    );
}

/// Fall 10: Alle Struktur- und Eingabefehler sind Client-Faults.
#[test]
fn structural_errors_carry_client_fault_code() {
    let missing_b = envelope(&submit_element(&format!(
        "{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0.1"),
        field("operator", "+"),
    )));
    let bad_uuid = envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", "keine-uuid"),
        field("operand_a", "0.1"),
        field("operator", "+"),
        field("operand_b", "0.2"),
    )));
    let cases: [(&str, String); 7] = [
        (
            "falscher Wurzel-Namespace",
            "<Envelope><Body/></Envelope>".to_string(),
        ),
        (
            "Envelope ohne Body",
            format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"/>"),
        ),
        (
            "Body ohne SubmitCalculationRequest",
            envelope(&format!(
                "<calc:SomethingElse xmlns:calc=\"{CALC_NS}\"/>"
            )),
        ),
        ("fehlendes operand_b", missing_b),
        ("ungültige UUID", bad_uuid),
        (
            "nicht wohlgeformtes XML",
            format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\">"),
        ),
        (
            "Request über 64 KiB",
            format!(
                "<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><!--{}--><soapenv:Body/></soapenv:Envelope>",
                "x".repeat(70_000)
            ),
        ),
    ];
    for (label, xml) in cases {
        let err = match parse_submit_request(xml.as_bytes()) {
            Err(err) => err,
            Ok(_) => panic!("{label} hätte abgelehnt werden müssen"),
        };
        assert!(
            matches!(err.fault_code(), SoapFaultCode::Client),
            "fault_code() für {label} muss Client sein"
        );
    }
}

/// Fall 11: Die Antwort ist ein SOAP-1.1-Envelope mit
/// SubmitCalculationResponse, der UUID und dem Status accepted.
#[test]
fn submit_response_contains_envelope_uuid_and_accepted() {
    let xml = build_submit_response(UUID);
    assert!(xml.contains(ENV_NS), "Envelope-Namespace fehlt: {xml}");
    assert!(xml.contains("Envelope"), "Envelope-Element fehlt: {xml}");
    assert!(xml.contains("Body"), "Body-Element fehlt: {xml}");
    assert!(
        xml.contains("SubmitCalculationResponse"),
        "SubmitCalculationResponse fehlt: {xml}"
    );
    assert!(xml.contains(UUID), "calculation_id fehlt: {xml}");
    assert!(xml.contains("accepted"), "Status accepted fehlt: {xml}");
    assert!(
        xml.contains(CALC_NS),
        "Fachlicher Namespace fehlt in der Antwort: {xml}"
    );
}

/// Fall 12: Ein Client-Fault ist ein SOAP-1.1-Envelope mit soapenv:Fault,
/// unqualifizierten Kindern faultcode/faultstring und dem Text
/// soapenv:Client samt Meldung.
#[test]
fn client_fault_has_unqualified_children_and_client_code() {
    const MESSAGE: &str = "Der SOAP-Request ist ungültig.";
    let xml = build_soap_fault(SoapFaultCode::Client, MESSAGE);
    assert!(xml.contains(ENV_NS), "Envelope-Namespace fehlt: {xml}");
    assert!(xml.contains("soapenv:Fault"), "soapenv:Fault fehlt: {xml}");
    assert!(
        xml.contains("<faultcode>") && xml.contains("</faultcode>"),
        "faultcode muss unqualifiziert sein: {xml}"
    );
    assert!(
        xml.contains("<faultstring>") && xml.contains("</faultstring>"),
        "faultstring muss unqualifiziert sein: {xml}"
    );
    assert!(
        xml.contains("soapenv:Client"),
        "Faultcode soapenv:Client fehlt: {xml}"
    );
    assert!(xml.contains(MESSAGE), "Faultstring-Meldung fehlt: {xml}");
}

/// Ergänzung zu Fall 12: Die Server-Variante trägt soapenv:Server.
#[test]
fn server_fault_carries_server_code() {
    let xml = build_soap_fault(SoapFaultCode::Server, "Interner Fehler.");
    assert!(
        xml.contains("soapenv:Server"),
        "Faultcode soapenv:Server fehlt: {xml}"
    );
    assert!(xml.contains("Interner Fehler."), "Meldung fehlt: {xml}");
}

/// Fall 13: Das WSDL enthält Service, PortType, Binding, Port, Messages,
/// elementFormDefault, SOAP-Transport, SOAPAction und die Endpoint-Adresse.
#[test]
fn wsdl_contains_all_contract_markers() {
    const ENDPOINT: &str = "http://backend:8001/ws/calculator";
    let wsdl = build_wsdl(ENDPOINT);
    assert!(
        wsdl.contains("targetNamespace") && wsdl.contains(CALC_NS),
        "targetNamespace {CALC_NS} fehlt"
    );
    for marker in [
        "CalculatorSoapService",
        "elementFormDefault=\"qualified\"",
        "SubmitCalculationRequestMessage",
        "SubmitCalculationResponseMessage",
        "CalculatorSoapPortType",
        "CalculatorSoapBinding",
        "http://schemas.xmlsoap.org/soap/http",
        "urn:verteilter-taschenrechner:soap:v1#SubmitCalculation",
        ENDPOINT,
    ] {
        assert!(wsdl.contains(marker), "WSDL-Marker fehlt: {marker}");
    }
    // "SubmitCalculation" und "CalculatorSoapPort" sind Teilstrings anderer
    // Marker; die quoted-Form erzwingt eigenständige Namen.
    assert!(
        wsdl.contains("\"SubmitCalculation\"") || wsdl.contains("'SubmitCalculation'"),
        "Operationsname SubmitCalculation fehlt eigenständig"
    );
    assert!(
        wsdl.contains("\"CalculatorSoapPort\"") || wsdl.contains("'CalculatorSoapPort'"),
        "Portname CalculatorSoapPort fehlt eigenständig"
    );
}

/// Fall 14: Whitespace um Feldtexte wird getrimmt, innen liegende Werte
/// bleiben unverändert.
#[test]
fn field_text_whitespace_is_trimmed() {
    let xml = envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", &format!("  {UUID}\n")),
        field("operand_a", " 0.1 "),
        field("operator", "\t+\t"),
        field("operand_b", "\n 0.2 "),
    )));
    let request = parse_ok("Request mit Whitespace um Feldtexte", &xml);
    assert_eq!(request.calculation_id, UUID);
    assert_eq!(request.operand_a, "0.1");
    assert_eq!(request.operator, "+");
    assert_eq!(request.operand_b, "0.2");
}

// ---------------------------------------------------------------------
// Devil-Gate: Grenzfälle
// ---------------------------------------------------------------------

const SIZE_LIMIT_MESSAGE: &str =
    "Der SOAP-Request überschreitet das erlaubte Größenlimit von 64 KiB.";
const SECURITY_MESSAGE: &str =
    "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";

/// Baut einen sonst gültigen Request mit exakt `total_len` Bytes: Ein
/// Kommentar zwischen Body und Envelope-Ende füllt auf. Alle Zeichen sind
/// ASCII, `len()` ist damit die Byte-Länge.
fn request_with_exact_len(total_len: usize) -> String {
    let base = valid_request_xml();
    let overhead = "<!---->".len();
    assert!(
        total_len >= base.len() + overhead,
        "Ziellänge {total_len} ist kleiner als der Basis-Request ({})",
        base.len()
    );
    let filler = "x".repeat(total_len - base.len() - overhead);
    let comment = format!("<!--{filler}-->");
    let xml = base.replace(
        "</soapenv:Envelope>",
        &format!("{comment}</soapenv:Envelope>"),
    );
    assert_eq!(xml.len(), total_len, "Konstruktionsfehler: Byte-Länge");
    xml
}

/// Ein Request muss abgelehnt werden und einen Client-Fault tragen; der
/// genaue Fehlertext ist für diese Strukturfälle nicht festgelegt.
fn assert_client_rejection(label: &str, xml: &str) {
    match parse_submit_request(xml.as_bytes()) {
        Err(err) => assert!(
            matches!(err.fault_code(), SoapFaultCode::Client),
            "fault_code() für {label} muss Client sein"
        ),
        Ok(_) => panic!("{label} hätte abgelehnt werden müssen"),
    }
}

/// Devil 1a: Exakt 65536 Bytes dürfen nicht am Größenlimit scheitern.
/// Entweder gültig oder an anderer Stelle abgelehnt — nie mit der
/// Größenlimit-Meldung.
#[test]
fn request_at_exact_size_limit_is_not_rejected_for_size() {
    let xml = request_with_exact_len(SOAP_REQUEST_LIMIT_BYTES);
    match parse_submit_request(xml.as_bytes()) {
        Ok(_) => {}
        Err(err) => assert_ne!(
            err.to_string(),
            SIZE_LIMIT_MESSAGE,
            "exakt 65536 Bytes dürfen nicht am Größenlimit scheitern"
        ),
    }
}

/// Devil 1b: Exakt 65537 Bytes (ein Byte über dem Limit) werden mit
/// wörtlicher Größenlimit-Meldung abgelehnt.
#[test]
fn request_one_byte_over_limit_is_rejected_with_exact_message() {
    let xml = request_with_exact_len(SOAP_REQUEST_LIMIT_BYTES + 1);
    parse_err("Request mit exakt 65537 Bytes", &xml, SIZE_LIMIT_MESSAGE);
}

/// Devil 2: Ein DOCTYPE ohne Entity-Nutzung wird dennoch aus
/// Sicherheitsgründen abgewiesen (DOCTYPE ist grundsätzlich verboten).
#[test]
fn doctype_without_entity_use_is_rejected_with_exact_message() {
    let xml = format!(
        "<!DOCTYPE soapenv:Envelope>{}",
        valid_request_xml()
    );
    parse_err("DOCTYPE ohne Entity-Nutzung", &xml, SECURITY_MESSAGE);
}

/// Devil 3: Numerische Zeichenreferenzen werden expandiert: `&#43;` ist
/// "+", `&#46;` ist ".".
#[test]
fn numeric_character_references_are_expanded() {
    let xml = envelope(&submit_element(&format!(
        "{}{}{}{}",
        field("calculation_id", UUID),
        field("operand_a", "0&#46;1"),
        field("operator", "&#43;"),
        field("operand_b", "0.2"),
    )));
    let request = parse_ok("Request mit numerischen Zeichenreferenzen", &xml);
    assert_eq!(request.operand_a, "0.1");
    assert_eq!(request.operator, "+");
}

/// Devil 4: Strukturstrenge — jede Abweichung ist ein Client-Fault, kein
/// Erfolg: unqualifiziertes Kind, doppeltes Feld, falsche Reihenfolge,
/// Zusatzkind, zwei Requests im Body, leeres Pflichtfeld.
#[test]
fn structural_deviations_are_rejected_as_client_faults() {
    let id = field("calculation_id", UUID);
    let a = field("operand_a", "0.1");
    let op = field("operator", "+");
    let b = field("operand_b", "0.2");
    let full = format!("{id}{a}{op}{b}");
    let cases: [(&str, String); 6] = [
        (
            "unqualifiziertes Kind calculation_id",
            envelope(&submit_element(&format!(
                "<calculation_id>{UUID}</calculation_id>{a}{op}{b}"
            ))),
        ),
        (
            "doppeltes operand_b",
            envelope(&submit_element(&format!("{id}{a}{op}{b}{b}"))),
        ),
        (
            "operand_b vor operand_a",
            envelope(&submit_element(&format!("{id}{b}{a}{op}"))),
        ),
        (
            "zusätzliches calc:extra",
            envelope(&submit_element(&format!("{full}<calc:extra/>"))),
        ),
        (
            "zwei SubmitCalculationRequest im Body",
            envelope(&format!(
                "{}{}",
                submit_element(&full),
                submit_element(&full)
            )),
        ),
        (
            "leeres calc:operator",
            envelope(&submit_element(&format!("{id}{a}<calc:operator/>{b}"))),
        ),
    ];
    for (label, xml) in cases {
        assert_client_rejection(label, &xml);
    }
}

/// Devil 5: Ein optionales UTF-8-BOM vor XML-Deklaration bzw. Wurzel wird
/// akzeptiert.
#[test]
fn utf8_bom_is_accepted() {
    let with_declaration = format!(
        "\u{FEFF}<?xml version=\"1.0\" encoding=\"UTF-8\"?>{}",
        valid_request_xml()
    );
    let without_declaration = format!("\u{FEFF}{}", valid_request_xml());
    for (label, xml) in [
        ("BOM vor XML-Deklaration", with_declaration),
        ("BOM vor Wurzel", without_declaration),
    ] {
        let request = parse_ok(label, &xml);
        assert_eq!(request.calculation_id, UUID, "calculation_id bei {label}");
        assert_eq!(request.operator, "+", "operator bei {label}");
    }
}

/// Devil 6: Leere Eingabe und Nur-Whitespace sind nicht wohlgeformt und
/// werden mit wörtlicher Abweisungsmeldung abgelehnt.
#[test]
fn empty_and_whitespace_only_input_is_rejected_with_exact_message() {
    for (label, input) in [("leere Eingabe", ""), ("Nur-Whitespace", " \n\t ")] {
        parse_err(label, input, SECURITY_MESSAGE);
    }
}

/// Devil 7: Ein SOAP-1.2-Envelope ist kein SOAP-1.1-Envelope und wird mit
/// wörtlicher Meldung abgelehnt.
#[test]
fn soap_12_envelope_is_rejected_with_exact_message() {
    let xml = "<soapenv:Envelope xmlns:soapenv=\"http://www.w3.org/2003/05/soap-envelope\">\
               <soapenv:Body/></soapenv:Envelope>";
    parse_err(
        "SOAP-1.2-Envelope",
        xml,
        "Das Wurzelelement ist kein SOAP-1.1-Envelope.",
    );
}

// ---------------------------------------------------------------------
// Devil-Gate: parse_submit_response-Fehlerpfade (SPECS §4)
// ---------------------------------------------------------------------

/// Baut den fachlichen Antwortkörper `calc:SubmitCalculationResponse`.
fn response_element(fields: &str) -> String {
    format!(
        "<calc:SubmitCalculationResponse xmlns:calc=\"{CALC_NS}\">{fields}</calc:SubmitCalculationResponse>"
    )
}

/// Eine Antwort muss abgelehnt werden; ein `Ok` bricht den Test mit Meldung
/// ab (kein stilles Fallback).
fn parse_response_err(label: &str, xml: &str) -> SoapError {
    match parse_submit_response(xml.as_bytes()) {
        Err(err) => err,
        Ok(response) => panic!(
            "{label} hätte abgelehnt werden müssen, war aber {:?}",
            (response.calculation_id, response.status)
        ),
    }
}

/// Regression: Die selbst erzeugte Annahme-Antwort ist wieder parsebar und
/// liefert UUID und Status `accepted` (SPECS §4: Response bestätigt die
/// Annahme).
#[test]
fn submit_response_round_trips_through_parser() {
    let xml = build_submit_response(UUID);
    match parse_submit_response(xml.as_bytes()) {
        Ok(response) => {
            assert_eq!(response.calculation_id, UUID);
            assert_eq!(response.status, "accepted");
        }
        Err(err) => panic!("gültige Annahme-Antwort hätte parsebar sein müssen: {err}"),
    }
}

/// SPECS §4 (Parsing und Sicherheit): Nicht wohlgeformtes XML wird abgelehnt.
#[test]
fn malformed_response_is_rejected() {
    let truncated = format!("<soapenv:Envelope xmlns:soapenv=\"{ENV_NS}\"><soapenv:Body>");
    parse_response_err("abgeschnittenes XML", &truncated);
    parse_response_err("leere Eingabe", "");
    parse_response_err(
        "Wurzel ohne Namespace",
        "<Envelope><Body/></Envelope>",
    );
}

/// SPECS §4 und AGENTS.md §2: `DOCTYPE`, DTD und externe Entitäten werden
/// auch in Antworten abgewiesen (XXE-Schutz).
#[test]
fn response_with_doctype_or_external_entity_is_rejected() {
    let internal = format!(
        "<?xml version=\"1.0\"?>\
         <!DOCTYPE soapenv:Envelope [<!ENTITY eingeschleust \"accepted\">]>{}",
        envelope(&response_element(&format!(
            "{}{}",
            field("calculation_id", UUID),
            field("status", "&eingeschleust;"),
        )))
    );
    parse_response_err("DOCTYPE mit interner Entity", &internal);

    let external = format!(
        "<?xml version=\"1.0\"?>\
         <!DOCTYPE soapenv:Envelope SYSTEM \"http://example.invalid/evil.dtd\">{}",
        envelope(&response_element(&format!(
            "{}{}",
            field("calculation_id", UUID),
            field("status", "accepted"),
        )))
    );
    parse_response_err("DOCTYPE mit externer Entität", &external);
}

/// SPECS §4: Beide Pflichtfelder müssen vorhanden und nicht leer sein. Ein
/// fehlendes Feld wird benannt, nicht verschluckt.
#[test]
fn response_with_missing_or_empty_required_field_is_rejected() {
    let missing_status = envelope(&response_element(&field("calculation_id", UUID)));
    let err = parse_response_err("Antwort ohne status", &missing_status);
    assert_eq!(
        err.to_string(),
        "Pflichtfeld 'status' fehlt in der SOAP-Antwort."
    );

    let empty_status = envelope(&response_element(&format!(
        "{}{}",
        field("calculation_id", UUID),
        "<calc:status></calc:status>",
    )));
    let err = parse_response_err("Antwort mit leerem status", &empty_status);
    assert_eq!(
        err.to_string(),
        "Pflichtfeld 'status' fehlt in der SOAP-Antwort."
    );
}

/// SPECS §4: Eine SOAP-Fault-Antwort ist kein erfolgreicher SOAP-Aufruf –
/// weder Client- noch Server-Faults dürfen als Annahme durchgehen.
#[test]
fn soap_fault_body_is_not_a_successful_response() {
    for (label, fault) in [
        (
            "Client-Fault",
            build_soap_fault(SoapFaultCode::Client, "Ungültige Eingabe."),
        ),
        (
            "Server-Fault",
            build_soap_fault(SoapFaultCode::Server, "Dienst nicht bereit."),
        ),
    ] {
        parse_response_err(label, &fault);
    }
}

/// SPECS §4: Der Body muss genau eine SubmitCalculationResponse enthalten.
#[test]
fn response_body_without_submit_response_is_rejected() {
    let xml = envelope(&format!(
        "<calc:SomethingElse xmlns:calc=\"{CALC_NS}\"/>"
    ));
    parse_response_err("Body ohne SubmitCalculationResponse", &xml);
}
