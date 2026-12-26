//! gRPC-Client des Frontends (`calc_frontend::grpc_client`).
//!
//! Spricht den versionierten Protobuf-Vertrag `calculator.v1`
//! (docs/SPECS.md Abschnitt 4) über h2c auf Port 50051 an. Die Annahme ist
//! synchron; das Ergebnis kommt ausschliesslich über den Redis-Stream zurück.
//! Fehler werden auf `ports::BackendError` abgebildet (SPECS §4).

use std::time::Duration;

use async_trait::async_trait;
use calc_core::soap::SubmitCalculationRequest;
use tonic::metadata::MetadataValue;
use tonic::transport::{Channel, Endpoint};

use crate::ports::{BackendClient, BackendError};

/// Connect-Timeout Frontend → Backend (docs/SPECS.md §5).
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(1);
/// Read-Timeout Frontend → Backend (docs/SPECS.md §5).
pub const READ_TIMEOUT: Duration = Duration::from_secs(2);

/// Generierte Protobuf-Typen (`calculator.v1`).
mod pb {
    tonic::include_proto!("calculator.v1");
}

use pb::calculator_service_client::CalculatorServiceClient;
use pb::SubmitCalculationRequest as PbRequest;

/// Backend-Adapter auf Basis von tonic/prost (h2c).
pub struct GrpcBackendClient {
    channel: Channel,
}

impl GrpcBackendClient {
    /// Erzeugt einen Client mit den spezifizierten Timeouts.
    pub fn new(backend_grpc_url: String) -> Result<Self, BackendError> {
        let endpoint = Endpoint::from_shared(backend_grpc_url)
            .map_err(|err| BackendError::Transport(format!("Ungültige Backend-gRPC-URL: {err}")))?;
        let channel = endpoint.connect_timeout(CONNECT_TIMEOUT).connect_lazy();
        Ok(Self { channel })
    }

    /// Sendet den Auftrag, optional mit Bearer-Token für das Backend.
    async fn send(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
        bearer: Option<&str>,
    ) -> Result<(), BackendError> {
        let mut req = tonic::Request::new(PbRequest {
            calculation_id: request.calculation_id.clone(),
            operand_a: request.operand_a.clone(),
            operator: request.operator.clone(),
            operand_b: request.operand_b.clone(),
        });

        if let Some(traceparent) = traceparent {
            let value = MetadataValue::try_from(traceparent)
                .map_err(|err| BackendError::Transport(format!("Ungültiger traceparent: {err}")))?;
            req.metadata_mut().insert("traceparent", value);
        }
        if let Some(bearer) = bearer {
            let value = MetadataValue::try_from(format!("Bearer {bearer}")).map_err(|err| {
                BackendError::Transport(format!("Ungültige Bearer-Anmeldung ({err})"))
            })?;
            req.metadata_mut().insert("authorization", value);
        }

        req.set_timeout(READ_TIMEOUT);

        let mut client = CalculatorServiceClient::new(self.channel.clone());
        let response = client.submit_calculation(req).await.map_err(map_status)?;
        let response = response.into_inner();

        if response.status != "accepted" {
            return Err(BackendError::Transport(format!(
                "Unerwarteter Backend-Status: {}",
                response.status
            )));
        }
        if response.calculation_id != request.calculation_id {
            return Err(BackendError::Transport(format!(
                "Backend bestätigt eine fremde calculation_id: {} statt {}.",
                response.calculation_id, request.calculation_id
            )));
        }
        Ok(())
    }
}

/// Bildet einen gRPC-Status auf den Backend-Fehler ab (SPECS §4).
fn map_status(status: tonic::Status) -> BackendError {
    let message = status.message().to_string();
    match status.code() {
        tonic::Code::InvalidArgument => BackendError::Rejected(message),
        _ => {
            if message.is_empty() {
                BackendError::Transport("Backend nicht erreichbar.".to_string())
            } else {
                BackendError::Transport(message)
            }
        }
    }
}

#[async_trait]
impl BackendClient for GrpcBackendClient {
    async fn submit(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
    ) -> Result<(), BackendError> {
        self.send(request, traceparent, None).await
    }

    async fn submit_authenticated(
        &self,
        request: &SubmitCalculationRequest,
        traceparent: Option<&str>,
        bearer: &str,
    ) -> Result<(), BackendError> {
        self.send(request, traceparent, Some(bearer)).await
    }
}
