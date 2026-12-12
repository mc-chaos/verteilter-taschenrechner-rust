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
- Added the static WebUI under `services/webui/` (`index.html`, `styles.css`, `app.js`, `validation.js`, `otel-browser.js`): calculation form with client-side decimal validation (comma normalization, at most 10 fractional digits, inclusive ±1e12 bound, zero-divisor guard disabling the submit button), current-result display, and rendering of the ten most recent calculations from `GET /api/history` after `POST /api/calculate`; browser OpenTelemetry spans, logs, and the `webui.interaction.duration_ms` gauge are POSTed to the OTLP paths.
- Added the WebUI Nginx configuration (`services/webui/nginx.conf` and `security-headers.conf`, pinned `nginxinc/nginx-unprivileged:1.27.5-alpine-otel` image, listening on port 8080): security headers including the Content-Security-Policy, `no-store` for HTML with a sub-filtered W3C `traceparent` meta element and `no-cache` for static assets, `/api/` proxy to `frontend:8000` with a 30 r/s, burst 60 `nodelay` rate limit (`429` on excess), the exact POST-only OTLP routes (`/otel/v1/traces`, `/otel/v1/metrics`, `/otel/v1/logs`) capped at 256 KiB with the same limit and tracing disabled, `404` for other `/otel/` paths, and a direct `200 ok` `/healthz`.

### Changed

- Extended the `warden` role's write scope to `.github/workflows/` in the `060-role-write-scope` hook, `AGENTS.md`, and `docs/workflow.md`, so CI workflow files are maintained by `warden`.

### Fixed

- Capped SOAP error-body reads at 64 KiB and terminated reading at the first empty chunk, so keep-alive streams cannot cause unbounded reads or OOM.
