# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added the `calc-backend` SOAP/WSDL/health server and bounded asynchronous worker, with PostgreSQL persistence, Redis Streams publication, and graceful shutdown.
- `calc-core::soap` adds SOAP 1.1 request parsing with strict namespace, field-order, required-field, UUID, and whitespace validation; it rejects DOCTYPE/DTD and external entities, limits requests to 64 KiB, and generates responses, faults, and WSDL.
- `calc-core` validates operand types, enforces inclusive ±1e12 bounds and at most 10 fractional digits, rejects exact `NaN`/`Infinity` tokens, and accepts only `+`, `-`, `*`, and `/` operators, with the specified German error messages.
- `calc-core` decimal arithmetic backed by `num-bigint`, with exact addition, subtraction, and multiplication; division rounds once to 10 decimal places using `ROUND_HALF_UP`. Canonical output uses fixed-point notation, strips trailing zeros, and normalizes negative zero to `0`.
- Rust workspace skeleton with a root crate and member crates `crates/calc-core`, `services/backend`, and `services/frontend`.
- Standalone test workspace in `tests/` with path dependencies and a smoke test.
- Added the `calc-frontend` service implementing the REST API (`POST /api/calculate`, `GET /api/history`, `GET /api/health`, `GET /healthz`), a SOAP 1.1 client with bounded 64 KiB error-body reads and a testable `ChunkSource` seam, a Redis reader (`XREAD COUNT 1 BLOCK 5000`), a PostgreSQL history reader, and an OTLP HTTP gateway (256 KiB limit) with a TCP relay on port 4317.

### Fixed

- Capped SOAP error-body reads at 64 KiB and terminated reading at the first empty chunk, so keep-alive streams cannot cause unbounded reads or OOM.
