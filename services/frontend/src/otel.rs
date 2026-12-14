//! OTLP-Gateway des Frontends (`calc_frontend::otel`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::ports::{ForwardError, OtelForwarder, Signal};

/// OTLP-HTTP-Gateway: reicht Requests an den Collector weiter und zählt die
/// weitergeleiteten Signale (docs/SPECS.md §3/§7). Die Zähler zählen Requests,
/// keine geparsten Spans/Punkte/Records.
pub struct OtelGateway {
    forwarder: Arc<dyn OtelForwarder>,
    accepted_spans: AtomicU64,
    failed_spans: AtomicU64,
    accepted_metric_points: AtomicU64,
    accepted_log_records: AtomicU64,
}

impl OtelGateway {
    /// Erzeugt das Gateway mit dem gegebenen Forwarder.
    pub fn new(forwarder: Arc<dyn OtelForwarder>) -> Self {
        Self {
            forwarder,
            accepted_spans: AtomicU64::new(0),
            failed_spans: AtomicU64::new(0),
            accepted_metric_points: AtomicU64::new(0),
            accepted_log_records: AtomicU64::new(0),
        }
    }

    /// Anzahl erfolgreich weitergeleiteter Traces-Requests.
    pub fn accepted_spans(&self) -> u64 {
        self.accepted_spans.load(Ordering::Relaxed)
    }

    /// Anzahl abgewiesener oder fehlgeschlagener Exports.
    ///
    /// Der Health-Vertrag (§3) kennt nur diesen einen Fehlerzähler. Er zählt
    /// deshalb jeden Export, den der Collector nicht mit 2xx beantwortet hat
    /// oder der transportseitig fehlschlug, unabhängig vom Signal.
    pub fn failed_spans(&self) -> u64 {
        self.failed_spans.load(Ordering::Relaxed)
    }

    /// Anzahl erfolgreich weitergeleiteter Metrik-Requests.
    pub fn accepted_metric_points(&self) -> u64 {
        self.accepted_metric_points.load(Ordering::Relaxed)
    }

    /// Anzahl erfolgreich weitergeleiteter Logs-Requests.
    pub fn accepted_log_records(&self) -> u64 {
        self.accepted_log_records.load(Ordering::Relaxed)
    }

    /// Leitet ein Signal an den Collector weiter und aktualisiert die Zähler.
    pub async fn forward(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
        authorization: Option<&str>,
    ) -> Result<u16, ForwardError> {
        let result = self
            .forwarder
            .forward_with_authorization(signal, content_type, body, authorization)
            .await;
        // Nur eine 2xx-Antwort des Collectors ist eine Annahme. Ein 4xx (oder
        // jeder andere Nicht-2xx-Status) ist eine Abweisung und zählt nie als
        // accepted; er landet im Fehlerzähler und wird an den Aufrufer
        // durchgereicht, statt still als Erfolg zu gelten.
        match &result {
            Ok(status) if (200..=299).contains(status) => match signal {
                Signal::Traces => {
                    self.accepted_spans.fetch_add(1, Ordering::Relaxed);
                }
                Signal::Metrics => {
                    self.accepted_metric_points.fetch_add(1, Ordering::Relaxed);
                }
                Signal::Logs => {
                    self.accepted_log_records.fetch_add(1, Ordering::Relaxed);
                }
            },
            Ok(_) | Err(_) => {
                self.failed_spans.fetch_add(1, Ordering::Relaxed);
            }
        }
        result
    }
}

/// HTTP-Forwarder, der OTLP-Requests per `reqwest` an den Collector sendet.
pub struct HttpOtelForwarder {
    client: reqwest::Client,
    otlp_http_addr: String,
    collector_token: Option<String>,
}

impl HttpOtelForwarder {
    /// Erzeugt einen Forwarder für einen Collector-HTTP-Endpunkt.
    pub fn new(otlp_http_addr: String) -> Result<Self, ForwardError> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|err| {
                ForwardError::new(format!("OTLP-Client konnte nicht erstellt werden: {err}"))
            })?;
        Ok(Self {
            client,
            otlp_http_addr,
            collector_token: None,
        })
    }

    /// Hinterlegt einen Collector-Token, der ohne Aufrufer-Header als
    /// `Bearer` gesendet wird.
    pub fn with_collector_token(mut self, token: impl Into<String>) -> Self {
        self.collector_token = Some(token.into());
        self
    }

    /// Collector-Pfad eines Signals.
    fn path_for(signal: Signal) -> &'static str {
        match signal {
            Signal::Traces => "/v1/traces",
            Signal::Metrics => "/v1/metrics",
            Signal::Logs => "/v1/logs",
        }
    }
}

#[async_trait]
impl OtelForwarder for HttpOtelForwarder {
    async fn forward(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
    ) -> Result<u16, ForwardError> {
        self.forward_with_authorization(signal, content_type, body, None)
            .await
    }

    /// Reicht den `Authorization`-Header durch; ohne Aufrufer-Header wird der
    /// hinterlegte Collector-Token als `Bearer` gesetzt.
    async fn forward_with_authorization(
        &self,
        signal: Signal,
        content_type: &str,
        body: &[u8],
        authorization: Option<&str>,
    ) -> Result<u16, ForwardError> {
        let url = format!("{}{}", self.otlp_http_addr, Self::path_for(signal));
        let authorization = authorization.map(str::to_string).or_else(|| {
            self.collector_token
                .as_ref()
                .map(|token| format!("Bearer {token}"))
        });
        let mut request = self
            .client
            .post(url)
            .header(reqwest::header::CONTENT_TYPE, content_type);
        if let Some(authorization) = authorization {
            request = request.header(reqwest::header::AUTHORIZATION, authorization);
        }
        let response = request
            .body(body.to_vec())
            .send()
            .await
            .map_err(|err| ForwardError::new(format!("OTLP-Request fehlgeschlagen: {err}")))?;
        Ok(response.status().as_u16())
    }
}

/// TCP-Relay von Port 4317 zum Collector-gRPC (docs/SPECS.md §3/§6).
pub async fn run_grpc_relay(
    bind_addr: &str,
    collector_grpc_addr: &str,
) -> Result<(), std::io::Error> {
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    loop {
        let (mut inbound, _peer) = listener.accept().await?;
        // Ein nicht erreichbarer Collector ist ein Fehler des Relays, kein
        // stiller Abbruch: er wird an den Aufrufer gemeldet.
        let mut outbound = tokio::net::TcpStream::connect(collector_grpc_addr).await?;
        tokio::spawn(async move {
            let _ = tokio::io::copy_bidirectional(&mut inbound, &mut outbound).await;
        });
    }
}

/// Erste Wartezeit zwischen zwei Neustarts des Relays.
const RELAY_INITIAL_BACKOFF: Duration = Duration::from_millis(250);
/// Obergrenze der Wartezeit zwischen zwei Neustarts des Relays.
const RELAY_MAX_BACKOFF: Duration = Duration::from_secs(30);

/// Startet [`run_grpc_relay`] nach einem Fehler mit begrenztem Backoff neu.
///
/// Ein Connect-Fehler beendet das Relay damit nicht mehr dauerhaft: es wird
/// erneut gestartet, bis der Collector wieder erreichbar ist. Die Wartezeit
/// wächst exponentiell und ist auf [`RELAY_MAX_BACKOFF`] begrenzt, sodass
/// keine enge Wiederholungsschleife entsteht. Jeder Fehlschlag wird auf
/// `stderr` gemeldet; es gibt keinen stillen Fallback.
pub async fn run_grpc_relay_with_restart(bind_addr: &str, collector_grpc_addr: &str) {
    let mut backoff = RELAY_INITIAL_BACKOFF;
    let mut attempt: u64 = 1;
    loop {
        match run_grpc_relay(bind_addr, collector_grpc_addr).await {
            Ok(()) => {
                eprintln!("OTLP-TCP-Relay beendet; Neustart in {backoff:?}");
            }
            Err(err) => {
                eprintln!(
                    "OTLP-TCP-Relay beendet (Versuch {attempt}): {err}; Neustart in {backoff:?}"
                );
                attempt += 1;
            }
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(RELAY_MAX_BACKOFF);
    }
}
