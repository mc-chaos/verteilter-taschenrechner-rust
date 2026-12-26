//! gRPC-Service des Backends (`calc_backend::grpc`).
//!
//! Bedient den versionierten Protobuf-Vertrag `calculator.v1`
//! (docs/SPECS.md Abschnitt 4) über h2c auf einem bereits gebundenen
//! TCP-Listener. Die Annahme ist synchron, die Verarbeitung läuft wie im
//! bestehenden SOAP-Ablauf asynchron über den Worker (DB-Commit vor
//! Redis-Publish). Fehler werden auf die gRPC-Statuscodes aus SPECS §4
//! abgebildet.

use std::future::Future;
use std::sync::Arc;
use std::time::Instant;

use tonic::transport::server::TcpIncoming;
use tonic::transport::Server;
use tonic::{Request, Response, Status};

use crate::auth::{Identity, TokenValidator};
use crate::domain::ValidatedCalculation;
use crate::worker::Worker;

/// Generierte Protobuf-Typen (`calculator.v1`), flach exportiert.
pub mod pb {
    tonic::include_proto!("calculator.v1");

    pub use calculator_service_client::CalculatorServiceClient;
}

use pb::calculator_service_server::{CalculatorService, CalculatorServiceServer};

/// Maximal zulässige Größe einer gRPC-Nachricht in Bytes (SPECS §4: 64 KiB).
const GRPC_MESSAGE_LIMIT_BYTES: usize = 64 * 1024;
/// Meldung für ein erschöpftes Pending-Limit (SPECS §4).
const BUSY_MESSAGE: &str = "Der Berechnungsdienst ist ausgelastet; bitte später erneut versuchen.";
/// Meldung für einen nicht initialisierten Worker (SPECS §4).
const UNINITIALIZED_MESSAGE: &str = "Der Berechnungsdienst ist nicht initialisiert.";

/// Geteilter Zustand des gRPC-Servers.
pub struct GrpcState {
    /// Worker; `None`, solange der Dienst nicht initialisiert ist.
    pub worker: Option<Arc<Worker>>,
    /// Prüfer für Bearer-Access-Tokens.
    pub validator: Arc<TokenValidator>,
}

/// Innere Service-Implementierung des `CalculatorService`.
#[derive(Clone)]
struct CalculatorServiceInner {
    state: Arc<GrpcState>,
}

#[tonic::async_trait]
impl CalculatorService for CalculatorServiceInner {
    async fn submit_calculation(
        &self,
        request: Request<pb::SubmitCalculationRequest>,
    ) -> Result<Response<pb::SubmitCalculationResponse>, Status> {
        let identity = authenticate(&self.state.validator, request.metadata()).await?;
        let message = request.into_inner();

        let worker = self
            .state
            .worker
            .as_ref()
            .ok_or_else(|| Status::unavailable(UNINITIALIZED_MESSAGE))?;

        let calc = validated_calculation(&message)?;

        let permit = worker
            .try_reserve()
            .map_err(|_| Status::resource_exhausted(BUSY_MESSAGE))?;

        let calculation_id = calc.calculation_id().to_string();
        let task_id = calculation_id.clone();
        let owner = identity.owner();
        let accepted_at = Instant::now();
        let worker_for_task = Arc::clone(worker);
        let worker_for_error = Arc::clone(worker);

        // Annahme synchron; die Verarbeitung läuft wie im SOAP-Ablauf asynchron.
        // Fehler des Hintergrund-Tasks werden gemeldet, nicht verschluckt.
        tokio::spawn(async move {
            let _permit = permit;
            let join = tokio::spawn(async move {
                worker_for_task
                    .process_one_owned(calc, None, owner, accepted_at)
                    .await
            });
            match join.await {
                Ok(Ok(())) => {}
                Ok(Err(err)) => eprintln!("Berechnung {task_id} ist fehlgeschlagen: {err}"),
                Err(join_err) => {
                    eprintln!("Berechnung {task_id} ist abgestuerzt: {join_err}");
                    worker_for_error.publish_error(&task_id, None).await;
                }
            }
        });

        Ok(Response::new(pb::SubmitCalculationResponse {
            calculation_id,
            status: "accepted".to_string(),
        }))
    }
}

/// Startet den gRPC-Server (h2c, ohne TLS) auf dem bereits gebundenen Listener.
///
/// Das Nachrichtenlimit gilt für die gRPC-Nachricht (64 KiB); ein überlanger
/// Request wird mit einem Nicht-OK-Status abgewiesen.
pub async fn serve_grpc(
    listener: tokio::net::TcpListener,
    state: GrpcState,
) -> Result<(), tonic::transport::Error> {
    serve_grpc_with_shutdown(listener, state, std::future::pending()).await
}

/// Startet den gRPC-Server (h2c, ohne TLS) und fährt graceful herunter, sobald
/// sich das `shutdown`-Future auflöst; laufende Requests dürfen fertig werden.
pub async fn serve_grpc_with_shutdown<F>(
    listener: tokio::net::TcpListener,
    state: GrpcState,
    shutdown: F,
) -> Result<(), tonic::transport::Error>
where
    F: Future<Output = ()> + Send + 'static,
{
    let service = CalculatorServiceServer::new(CalculatorServiceInner {
        state: Arc::new(state),
    })
    .max_decoding_message_size(GRPC_MESSAGE_LIMIT_BYTES)
    .max_encoding_message_size(GRPC_MESSAGE_LIMIT_BYTES);

    Server::builder()
        .add_service(service)
        .serve_with_incoming_shutdown(TcpIncoming::from(listener), shutdown)
        .await
}

/// Prüft den Bearer-Token aus den gRPC-Metadaten und liefert die Identität.
async fn authenticate(
    validator: &TokenValidator,
    metadata: &tonic::metadata::MetadataMap,
) -> Result<Identity, Status> {
    let value = metadata
        .get("authorization")
        .ok_or_else(|| Status::unauthenticated("Der Authorization-Header fehlt."))?;
    let value = value.to_str().map_err(|_| {
        Status::unauthenticated("Der Authorization-Header ist kein gültiges ASCII.")
    })?;
    let (scheme, bearer) = value.split_once(' ').ok_or_else(|| {
        Status::unauthenticated("Der Authorization-Header ist kein Bearer-Token.")
    })?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return Err(Status::unauthenticated(
            "Der Authorization-Header ist kein Bearer-Token.",
        ));
    }
    let bearer = bearer.trim();
    if bearer.is_empty() {
        return Err(Status::unauthenticated("Das Bearer-Token ist leer."));
    }
    validator
        .validate(bearer)
        .await
        .map_err(|err| Status::unauthenticated(err.to_string()))
}

/// Validiert die gRPC-Anfrage fachlich (Operanden, Operator, Division durch Null).
fn validated_calculation(
    message: &pb::SubmitCalculationRequest,
) -> Result<ValidatedCalculation, Status> {
    let request = calc_core::soap::SubmitCalculationRequest {
        calculation_id: message.calculation_id.clone(),
        operand_a: message.operand_a.clone(),
        operator: message.operator.clone(),
        operand_b: message.operand_b.clone(),
    };
    ValidatedCalculation::from_request(&request)
        .map_err(|err| Status::invalid_argument(err.to_string()))
}
