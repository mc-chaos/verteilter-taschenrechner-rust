//! SOAP-1.1-Protokoll des Domänenkerns `calc_core`.
//!
//! Parst `calc:SubmitCalculationRequest`-Elemente XXE-sicher mit `quick-xml`,
//! validiert UUIDs mit `uuid` und serialisiert Antworten, Faults und die
//! WSDL-1.1-Beschreibung gemäß `docs/SPECS.md` Abschnitt 4.

use std::fmt;

use quick_xml::events::{BytesRef, Event};
use quick_xml::name::ResolveResult;
use quick_xml::reader::NsReader;
use uuid::Uuid;

/// Maximal zulässige Größe eines SOAP-Request-Bodys in Bytes (64 KiB).
pub const SOAP_REQUEST_LIMIT_BYTES: usize = 65536;
/// Rechner-Namespace und WSDL-`targetNamespace`.
pub const SOAP_NAMESPACE: &str = "urn:verteilter-taschenrechner:soap:v1";
/// SOAP-1.1-Envelope-Namespace.
pub const SOAP_ENVELOPE_NAMESPACE: &str = "http://schemas.xmlsoap.org/soap/envelope/";

const SOAP_ACTION_SUBMIT: &str = "urn:verteilter-taschenrechner:soap:v1#SubmitCalculation";
const WSDL_NAMESPACE: &str = "http://schemas.xmlsoap.org/wsdl/";
const WSDL_SOAP_NAMESPACE: &str = "http://schemas.xmlsoap.org/wsdl/soap/";
const XSD_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema";

/// Meldung für einen SOAP-Request über dem Größenlimit (SPECS §4).
pub const SOAP_SIZE_MESSAGE: &str =
    "Der SOAP-Request überschreitet das erlaubte Größenlimit von 64 KiB.";
const MSG_OVERSIZED: &str = SOAP_SIZE_MESSAGE;
const MSG_MALFORMED: &str =
    "SOAP-Envelope ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
const MSG_NOT_ENVELOPE: &str = "Das Wurzelelement ist kein SOAP-1.1-Envelope.";
const MSG_NO_BODY: &str = "Der SOAP-Envelope enthält keinen Body.";
const MSG_NO_REQUEST: &str = "SOAP-Body enthält keinen SubmitCalculationRequest.";
const MSG_INVALID_UUID: &str = "calculation_id ist keine gültige UUID.";
const MSG_UNEXPECTED: &str = "Der SOAP-Request enthält ein unerwartetes Element.";

const FIELD_NAMES: [&str; 4] = ["calculation_id", "operand_a", "operator", "operand_b"];
const RESPONSE_FIELD_NAMES: [&str; 2] = ["calculation_id", "status"];

const MSG_RESPONSE_MALFORMED: &str =
    "SOAP-Antwort ist nicht wohlgeformt oder wurde aus Sicherheitsgründen abgewiesen.";
const MSG_NO_RESPONSE: &str = "SOAP-Body enthält keine SubmitCalculationResponse.";
const MSG_RESPONSE_UNEXPECTED: &str = "Die SOAP-Antwort enthält ein unerwartetes Element.";

/// Ein geparster `calc:SubmitCalculationRequest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmitCalculationRequest {
    /// UUID des Auftrags als String.
    pub calculation_id: String,
    /// Erster Operand als Dezimalstring.
    pub operand_a: String,
    /// Rechenoperator (`+`, `-`, `*` oder `/`).
    pub operator: String,
    /// Zweiter Operand als Dezimalstring.
    pub operand_b: String,
}

/// Eine geparste synchrone Annahme-Antwort `calc:SubmitCalculationResponse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmitCalculationResponse {
    /// Die vom Backend angenommene UUID.
    pub calculation_id: String,
    /// Bestätigungsstatus (spezifiziert: `accepted`).
    pub status: String,
}

/// SOAP-1.1-Fault-Code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoapFaultCode {
    /// Fehler liegt beim Aufrufer (`soapenv:Client`).
    Client,
    /// Fehler liegt beim Dienst (`soapenv:Server`).
    Server,
}

/// Fehler beim Parsen eines SOAP-Requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoapError {
    code: SoapFaultCode,
    message: String,
}

impl SoapError {
    /// Erzeugt einen Client-Fault mit der übergebenen deutschen Meldung.
    fn client(message: impl Into<String>) -> Self {
        Self {
            code: SoapFaultCode::Client,
            message: message.into(),
        }
    }

    /// Liefert den zugehörigen SOAP-1.1-Fault-Code.
    pub fn fault_code(&self) -> SoapFaultCode {
        self.code
    }
}

impl fmt::Display for SoapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SoapError {}

/// Parst einen SOAP-1.1-`SubmitCalculationRequest` aus rohen XML-Bytes.
///
/// Der Request-Body wird vor dem Parsen auf 64 KiB begrenzt. `DOCTYPE`,
/// DTDs und nicht vordefinierte Entity-Referenzen werden abgewiesen; die
/// vordefinierten XML-Entities und numerische Zeichenreferenzen werden
/// normal expandiert.
pub fn parse_submit_request(input: &[u8]) -> Result<SubmitCalculationRequest, SoapError> {
    if input.len() > SOAP_REQUEST_LIMIT_BYTES {
        return Err(SoapError::client(MSG_OVERSIZED));
    }

    let mut reader = NsReader::from_reader(input);
    {
        let config = reader.config_mut();
        config.check_end_names = true;
        config.expand_empty_elements = true;
    }

    let mut buf = Vec::new();
    let mut depth: usize = 0;
    let mut saw_root = false;
    let mut body_seen = false;
    let mut request_seen = false;
    let mut field_index: usize = 0;
    let mut current_field: Option<usize> = None;
    let mut text = String::new();
    let mut values: [Option<String>; 4] = [None, None, None, None];

    loop {
        let (ns, event) = match reader.read_resolved_event_into(&mut buf) {
            Ok(pair) => pair,
            Err(_) => return Err(SoapError::client(MSG_MALFORMED)),
        };

        match event {
            Event::Eof => break,
            Event::DocType(_) => return Err(SoapError::client(MSG_MALFORMED)),
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
            Event::CData(t) => {
                if current_field.is_some() {
                    text.push_str(&String::from_utf8_lossy(&t));
                }
            }
            Event::Text(t) => {
                if current_field.is_some() {
                    match t.decode() {
                        Ok(decoded) => text.push_str(&decoded),
                        Err(_) => return Err(SoapError::client(MSG_MALFORMED)),
                    }
                }
            }
            Event::GeneralRef(r) => {
                if current_field.is_some() {
                    match resolve_reference(&r) {
                        Some(resolved) => text.push_str(&resolved),
                        None => return Err(SoapError::client(MSG_MALFORMED)),
                    }
                }
            }
            Event::Start(e) => {
                let name = e.local_name().into_inner();
                match depth {
                    0 => {
                        if saw_root {
                            return Err(SoapError::client(MSG_MALFORMED));
                        }
                        if ns_is(&ns, SOAP_ENVELOPE_NAMESPACE.as_bytes()) && name == b"Envelope" {
                            saw_root = true;
                            depth = 1;
                        } else {
                            return Err(SoapError::client(MSG_NOT_ENVELOPE));
                        }
                    }
                    1 => {
                        if ns_is(&ns, SOAP_ENVELOPE_NAMESPACE.as_bytes()) && name == b"Body" {
                            body_seen = true;
                            depth = 2;
                        } else {
                            return Err(SoapError::client(MSG_NO_BODY));
                        }
                    }
                    2 => {
                        if request_seen {
                            return Err(SoapError::client(MSG_NO_REQUEST));
                        }
                        if ns_is(&ns, SOAP_NAMESPACE.as_bytes())
                            && name == b"SubmitCalculationRequest"
                        {
                            request_seen = true;
                            depth = 3;
                        } else {
                            return Err(SoapError::client(MSG_NO_REQUEST));
                        }
                    }
                    3 => {
                        if current_field.is_some() || field_index >= FIELD_NAMES.len() {
                            return Err(SoapError::client(MSG_UNEXPECTED));
                        }
                        let expected = FIELD_NAMES[field_index].as_bytes();
                        if ns_is(&ns, SOAP_NAMESPACE.as_bytes()) && name == expected {
                            current_field = Some(field_index);
                            field_index += 1;
                            text.clear();
                            depth = 4;
                        } else {
                            return Err(SoapError::client(MSG_UNEXPECTED));
                        }
                    }
                    _ => return Err(SoapError::client(MSG_UNEXPECTED)),
                }
            }
            Event::Empty(_) => return Err(SoapError::client(MSG_MALFORMED)),
            Event::End(_) => match depth {
                4 => {
                    // Ein Feldende ohne geöffnetes Feld ist strukturell
                    // ungültig. Statt anzunehmen, dass das Feld offen ist,
                    // wird der Fehler als Client-Fault gemeldet.
                    let Some(idx) = current_field else {
                        return Err(SoapError::client(MSG_UNEXPECTED));
                    };
                    if text.trim().is_empty() {
                        return Err(SoapError::client(format!(
                            "Pflichtfeld '{}' fehlt im SOAP-Request.",
                            FIELD_NAMES[idx]
                        )));
                    }
                    values[idx] = Some(text.trim().to_string());
                    current_field = None;
                    depth = 3;
                }
                3 => {
                    if field_index < FIELD_NAMES.len() {
                        return Err(SoapError::client(format!(
                            "Pflichtfeld '{}' fehlt im SOAP-Request.",
                            FIELD_NAMES[field_index]
                        )));
                    }
                    depth = 2;
                }
                2 => {
                    if !request_seen {
                        return Err(SoapError::client(MSG_NO_REQUEST));
                    }
                    depth = 1;
                }
                1 => {
                    if !body_seen {
                        return Err(SoapError::client(MSG_NO_BODY));
                    }
                    depth = 0;
                }
                _ => return Err(SoapError::client(MSG_MALFORMED)),
            },
        }
    }

    if !saw_root || depth != 0 {
        return Err(SoapError::client(MSG_MALFORMED));
    }

    // Nach einem vollständigen, wohlgeformten Request sind alle vier Felder
    // vorhanden; die fehlenden Prüfungen erfolgen bereits oben.
    let calculation_id = values[0]
        .take()
        .ok_or_else(|| SoapError::client(MSG_MALFORMED))?;
    let operand_a = values[1]
        .take()
        .ok_or_else(|| SoapError::client(MSG_MALFORMED))?;
    let operator = values[2]
        .take()
        .ok_or_else(|| SoapError::client(MSG_MALFORMED))?;
    let operand_b = values[3]
        .take()
        .ok_or_else(|| SoapError::client(MSG_MALFORMED))?;

    if Uuid::parse_str(&calculation_id).is_err() {
        return Err(SoapError::client(MSG_INVALID_UUID));
    }

    Ok(SubmitCalculationRequest {
        calculation_id,
        operand_a,
        operator,
        operand_b,
    })
}

/// Erzeugt die synchrone Annahme-Bestätigung als SOAP-1.1-Response.
pub fn build_submit_response(calculation_id: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<soapenv:Envelope xmlns:soapenv=\"{envelope}\">\
<soapenv:Body>\
<calc:SubmitCalculationResponse xmlns:calc=\"{calc}\">\
<calc:calculation_id>{id}</calc:calculation_id>\
<calc:status>accepted</calc:status>\
</calc:SubmitCalculationResponse>\
</soapenv:Body>\
</soapenv:Envelope>",
        envelope = SOAP_ENVELOPE_NAMESPACE,
        calc = SOAP_NAMESPACE,
        id = xml_escape(calculation_id),
    )
}

/// Parst eine `calc:SubmitCalculationResponse` aus rohen XML-Bytes.
///
/// `DOCTYPE`, DTDs und nicht vordefinierte Entity-Referenzen werden wie beim
/// Request-Parsing abgewiesen. Beide Pflichtfelder müssen in der
/// spezifizierten Reihenfolge und im Rechner-Namespace vorhanden sein.
pub fn parse_submit_response(input: &[u8]) -> Result<SubmitCalculationResponse, SoapError> {
    let mut reader = NsReader::from_reader(input);
    {
        let config = reader.config_mut();
        config.check_end_names = true;
        config.expand_empty_elements = true;
    }

    let mut buf = Vec::new();
    let mut depth: usize = 0;
    let mut saw_root = false;
    let mut body_seen = false;
    let mut response_seen = false;
    let mut field_index: usize = 0;
    let mut current_field: Option<usize> = None;
    let mut text = String::new();
    let mut values: [Option<String>; 2] = [None, None];

    loop {
        let (ns, event) = match reader.read_resolved_event_into(&mut buf) {
            Ok(pair) => pair,
            Err(_) => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
        };

        match event {
            Event::Eof => break,
            Event::DocType(_) => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
            Event::CData(t) => {
                if current_field.is_some() {
                    text.push_str(&String::from_utf8_lossy(&t));
                }
            }
            Event::Text(t) => {
                if current_field.is_some() {
                    match t.decode() {
                        Ok(decoded) => text.push_str(&decoded),
                        Err(_) => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
                    }
                }
            }
            Event::GeneralRef(r) => {
                if current_field.is_some() {
                    match resolve_reference(&r) {
                        Some(resolved) => text.push_str(&resolved),
                        None => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
                    }
                }
            }
            Event::Start(e) => {
                let name = e.local_name().into_inner();
                match depth {
                    0 => {
                        if saw_root {
                            return Err(SoapError::client(MSG_RESPONSE_MALFORMED));
                        }
                        if ns_is(&ns, SOAP_ENVELOPE_NAMESPACE.as_bytes()) && name == b"Envelope" {
                            saw_root = true;
                            depth = 1;
                        } else {
                            return Err(SoapError::client(MSG_NOT_ENVELOPE));
                        }
                    }
                    1 => {
                        if ns_is(&ns, SOAP_ENVELOPE_NAMESPACE.as_bytes()) && name == b"Body" {
                            body_seen = true;
                            depth = 2;
                        } else {
                            return Err(SoapError::client(MSG_NO_BODY));
                        }
                    }
                    2 => {
                        if response_seen {
                            return Err(SoapError::client(MSG_NO_RESPONSE));
                        }
                        if ns_is(&ns, SOAP_NAMESPACE.as_bytes())
                            && name == b"SubmitCalculationResponse"
                        {
                            response_seen = true;
                            depth = 3;
                        } else {
                            return Err(SoapError::client(MSG_NO_RESPONSE));
                        }
                    }
                    3 => {
                        if current_field.is_some() || field_index >= RESPONSE_FIELD_NAMES.len() {
                            return Err(SoapError::client(MSG_RESPONSE_UNEXPECTED));
                        }
                        let expected = RESPONSE_FIELD_NAMES[field_index].as_bytes();
                        if ns_is(&ns, SOAP_NAMESPACE.as_bytes()) && name == expected {
                            current_field = Some(field_index);
                            field_index += 1;
                            text.clear();
                            depth = 4;
                        } else {
                            return Err(SoapError::client(MSG_RESPONSE_UNEXPECTED));
                        }
                    }
                    _ => return Err(SoapError::client(MSG_RESPONSE_UNEXPECTED)),
                }
            }
            Event::Empty(_) => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
            Event::End(_) => match depth {
                4 => {
                    // Wie beim Request: kein stilles Vertrauen darauf, dass
                    // das Feld offen ist, sondern ein echter Fehlerpfad.
                    let Some(idx) = current_field else {
                        return Err(SoapError::client(MSG_RESPONSE_UNEXPECTED));
                    };
                    if text.trim().is_empty() {
                        return Err(SoapError::client(format!(
                            "Pflichtfeld '{}' fehlt in der SOAP-Antwort.",
                            RESPONSE_FIELD_NAMES[idx]
                        )));
                    }
                    values[idx] = Some(text.trim().to_string());
                    current_field = None;
                    depth = 3;
                }
                3 => {
                    if field_index < RESPONSE_FIELD_NAMES.len() {
                        return Err(SoapError::client(format!(
                            "Pflichtfeld '{}' fehlt in der SOAP-Antwort.",
                            RESPONSE_FIELD_NAMES[field_index]
                        )));
                    }
                    depth = 2;
                }
                2 => {
                    if !response_seen {
                        return Err(SoapError::client(MSG_NO_RESPONSE));
                    }
                    depth = 1;
                }
                1 => {
                    if !body_seen {
                        return Err(SoapError::client(MSG_NO_BODY));
                    }
                    depth = 0;
                }
                _ => return Err(SoapError::client(MSG_RESPONSE_MALFORMED)),
            },
        }
    }

    if !saw_root || depth != 0 {
        return Err(SoapError::client(MSG_RESPONSE_MALFORMED));
    }

    let calculation_id = values[0]
        .take()
        .ok_or_else(|| SoapError::client(MSG_RESPONSE_MALFORMED))?;
    let status = values[1]
        .take()
        .ok_or_else(|| SoapError::client(MSG_RESPONSE_MALFORMED))?;
    Ok(SubmitCalculationResponse {
        calculation_id,
        status,
    })
}

/// Erzeugt einen SOAP-1.1-Fault mit unqualifizierten `faultcode`/`faultstring`.
pub fn build_soap_fault(fault_code: SoapFaultCode, message: &str) -> String {
    let code = match fault_code {
        SoapFaultCode::Client => "soapenv:Client",
        SoapFaultCode::Server => "soapenv:Server",
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<soapenv:Envelope xmlns:soapenv=\"{envelope}\">\
<soapenv:Body>\
<soapenv:Fault>\
<faultcode>{code}</faultcode>\
<faultstring>{message}</faultstring>\
</soapenv:Fault>\
</soapenv:Body>\
</soapenv:Envelope>",
        envelope = SOAP_ENVELOPE_NAMESPACE,
        code = code,
        message = xml_escape(message),
    )
}

/// Erzeugt die WSDL-1.1-Beschreibung des Calculator-Service.
pub fn build_wsdl(endpoint: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
<wsdl:definitions xmlns:wsdl=\"{wsdl}\" xmlns:soap=\"{soap}\" xmlns:xsd=\"{xsd}\" \
xmlns:tns=\"{calc}\" targetNamespace=\"{calc}\" name=\"CalculatorSoapService\">\
<wsdl:types>\
<xsd:schema targetNamespace=\"{calc}\" elementFormDefault=\"qualified\">\
<xsd:element name=\"SubmitCalculationRequest\">\
<xsd:complexType>\
<xsd:sequence>\
<xsd:element name=\"calculation_id\" type=\"xsd:string\"/>\
<xsd:element name=\"operand_a\" type=\"xsd:string\"/>\
<xsd:element name=\"operator\" type=\"xsd:string\"/>\
<xsd:element name=\"operand_b\" type=\"xsd:string\"/>\
</xsd:sequence>\
</xsd:complexType>\
</xsd:element>\
<xsd:element name=\"SubmitCalculationResponse\">\
<xsd:complexType>\
<xsd:sequence>\
<xsd:element name=\"calculation_id\" type=\"xsd:string\"/>\
<xsd:element name=\"status\" type=\"xsd:string\"/>\
</xsd:sequence>\
</xsd:complexType>\
</xsd:element>\
</xsd:schema>\
</wsdl:types>\
<wsdl:message name=\"SubmitCalculationRequestMessage\">\
<wsdl:part name=\"parameters\" element=\"tns:SubmitCalculationRequest\"/>\
</wsdl:message>\
<wsdl:message name=\"SubmitCalculationResponseMessage\">\
<wsdl:part name=\"parameters\" element=\"tns:SubmitCalculationResponse\"/>\
</wsdl:message>\
<wsdl:portType name=\"CalculatorSoapPortType\">\
<wsdl:operation name=\"SubmitCalculation\">\
<wsdl:input message=\"tns:SubmitCalculationRequestMessage\"/>\
<wsdl:output message=\"tns:SubmitCalculationResponseMessage\"/>\
</wsdl:operation>\
</wsdl:portType>\
<wsdl:binding name=\"CalculatorSoapBinding\" type=\"tns:CalculatorSoapPortType\">\
<soap:binding style=\"document\" transport=\"http://schemas.xmlsoap.org/soap/http\"/>\
<wsdl:operation name=\"SubmitCalculation\">\
<soap:operation soapAction=\"{action}\"/>\
<wsdl:input>\
<soap:body use=\"literal\"/>\
</wsdl:input>\
<wsdl:output>\
<soap:body use=\"literal\"/>\
</wsdl:output>\
</wsdl:operation>\
</wsdl:binding>\
<wsdl:service name=\"CalculatorSoapService\">\
<wsdl:port name=\"CalculatorSoapPort\" binding=\"tns:CalculatorSoapBinding\">\
<soap:address location=\"{endpoint}\"/>\
</wsdl:port>\
</wsdl:service>\
</wsdl:definitions>",
        wsdl = WSDL_NAMESPACE,
        soap = WSDL_SOAP_NAMESPACE,
        xsd = XSD_NAMESPACE,
        calc = SOAP_NAMESPACE,
        action = SOAP_ACTION_SUBMIT,
        endpoint = xml_escape(endpoint),
    )
}

/// Löst eine Entity- oder Zeichenreferenz auf. Erlaubt sind ausschließlich
/// numerische Zeichenreferenzen und die vordefinierten XML-Entities.
fn resolve_reference(reference: &BytesRef<'_>) -> Option<String> {
    match reference.resolve_char_ref() {
        Ok(Some(ch)) => return Some(ch.to_string()),
        Ok(None) => {}
        Err(_) => return None,
    }
    let name = reference.decode().ok()?;
    quick_xml::escape::unescape(&format!("&{name};"))
        .ok()
        .map(|value| value.into_owned())
}

/// Prüft, ob ein aufgelöster Elementname den erwarteten Namespace trägt.
fn ns_is(ns: &ResolveResult<'_>, expected: &[u8]) -> bool {
    matches!(ns, ResolveResult::Bound(n) if n.as_ref() == expected)
}

/// Escaped XML-Sonderzeichen in Text- und Attributwerten.
fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}
