# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Dokumentiert die Vorab-Freigabe für Rollen- und
  Berechtigungserweiterungen, den Skill-Review und den Agent-Bus-Verweis in
  den Agentenregeln; ergänzt den GitHub-Repository-Stand in
  `docs/project-start.md` sowie Hinweise in Workflow, Qualität und
  Kommunikation (`TASK-104`).
- Ergänzt den Bestand um 28 Template-Skills auf insgesamt 97 und erweitert
  `skills-lock.json` auf 93 Einträge (`TASK-103`).
- Ergänzt das Skill-Review-Register samt Abgleichskript und Advisory in
  `scripts/doctor.sh` sowie Dokumentation zu Agenten, Presets und Skill-Herkunft
  (`TASK-103`).
- Added the staged-Markdown link hook `pre-commit/050-markdown-links` and
  `scripts/check-docs.sh --strict` for documentation index, relative-link,
  and anchor checks.
- Added `.github/PULL_REQUEST_TEMPLATE.md` and the pointers
  `.github/copilot-instructions.md` and `.cursorrules`, which direct readers to
  `AGENTS.md`.
- Added an `external_directory` allow for
  `~/opencode/opencode-slim-test/_tpl_Project/*` for all agents; `edit`,
  `write`, and `apply_patch` are denied for that path. Shell permissions are
  unchanged.
- Added project-specific agent, communication, code-documentation, milestone
  completion, and skill-review documentation, plus 13 backlog and review
  templates.
- Added failure diagnostics to the Robot auth run: `scripts/run-robot.sh`
  saves container logs under `reports/robot/` before teardown, and CI uploads
  the reports and logs as the `robot-auth-artifacts` artifact on failure.
- Added the Robot Framework auth acceptance suite in `tests/robot/`, its
  `scripts/run-robot.sh` runner, and the independent `robot-auth` CI job.
  The suite checks IdP login and logout, user separation, unauthenticated
  API/OTLP responses, and the open health endpoints. `stack-up.sh
  --bootstrap` prepares Rauthy roles, users, and OIDC clients for a fresh
  database; the default startup behavior is unchanged.
- Replaced the frontend's SOAP backend client with the gRPC client for
  `calculator.v1.CalculatorService`. The frontend builder image now installs
  `protobuf-compiler` (`protoc`) for tonic/prost code generation. The client
  sends W3C `traceparent` as gRPC metadata, uses 1 s connect and 2 s request
  timeouts, and maps backend validation and transport failures to the existing
  REST responses; the legacy SOAP wording in transport-error messages remains.
- Added graceful shutdown to the backend gRPC server. On `SIGINT` or `SIGTERM`,
  it stops accepting new gRPC requests and lets in-flight requests finish
  before the worker drains its tasks.
- Switched the Compose frontend endpoint setting from `BACKEND_SOAP_URL` to
  `BACKEND_GRPC_URL`. The frontend currently reads the lowercase
  `backend_grpc_url` key instead, so Compose's identical default endpoint is
  still used through the built-in default rather than that override.
- Added the backend gRPC service (`TASK-87`) on h2c with a 64 KiB message
  limit, Bearer-token validation and the `INVALID_ARGUMENT`, `UNAVAILABLE`,
  `RESOURCE_EXHAUSTED` and `UNAUTHENTICATED` status mappings. The
  backend rejects non-UUID `calculation_id` values with `INVALID_ARGUMENT`
  before processing.
  The `calculator.v1.CalculatorService` Protobuf contract is in
  `proto/calculator.proto`. Its default bind address is `0.0.0.0:50051`
  (`grpc_bind_addr` override); Compose does not publish this port to the host.
  The Rust toolchain image now includes `protoc` (`protobuf-compiler`) for
  tonic/prost code generation.
- Added authentication and authorization (M11, `TASK-33.8`)
  in the WebUI, the frontend BFF, and the backend:
  Rauthy `0.38.3` is the IdP, with the roles `admin` and
  `user` and the users `admin`, `user1`, and `user2` (their
  passwords live only in `config/local-secrets.conf`).
  `scripts/rauthy-bootstrap.sh` seeds roles, users, and the
  Browser/BFF, Backend, Operator, and Collector OIDC
  clients idempotently; service-to-service calls use
  `client_credentials` with per-client audiences.
- Added the BFF login in the frontend: Authorization Code
  with PKCE via the Rauthy login page, an
  `HttpOnly`/`Secure`/`SameSite` session cookie, and
  token exchange to the backend audience. The access
  token stays in memory only. The backend validates
  `iss`, `exp`, its own `aud`, and `typ` `at+jwt` itself
  and enforces `owner=sub` server-side.
- Added the per-user history and single-result access:
  a `user` sees the newest 10 own entries, an `admin`
  the union of the newest 10 per user (at most 30 rows);
  retention keeps the newest 10 only for role `user`.
  `timeout` results are persisted with status `timeout`.
  `GET /api/results/{id}` answers uniformly `404` for
  missing, foreign, or foreign `timeout` entries.
- Added TLS on port `8443` via the `step-ca` dev CA:
  nginx terminates TLS, leaf certificates are issued
  and renewed in the `webui` container (`step ca renew`
  daemon) with SANs `localhost` and `webui`; the renewal
  credential comes only from the runtime environment.
- Added OIDC authentication at the OTLP collector: the
  OTLP receivers require a valid token; telemetry
  without one is discarded and the calculation continues.
- Added the M11 acceptance suite (`TASK-33.9`, 28 E2E
  tests passing): browser login via the Rauthy page,
  roles and ownership, per-user history, the admin
  union (at most 30 rows), uniform `404` without
  existence disclosure, and `401` for anonymous OTLP.
- Added the database migrations and roles for M11: a
  one-off `migrate` service (refinery) adds `owner_sub`,
  `owner_name`, and `status` (`done`/`error`/`timeout`),
  assigns ownerless legacy entries to `admin`, and adds
  the history indexes; DB roles are split into migrator
  (DDL), frontend (read), and backend (write/retention).
- Human decision (`TASK-25`): the release tag `v0.1.0`
  has been set on `main`. The human acceptance for
  M10 is now complete: `TASK-11` is `Done`,
  `TASK-11.6.1` (AC6) was released by a human, and
  `TASK-11.7` (AC7, the human test run) is `Done`;
  see `docs/abnahme.md`.
- Added `SECURITY.md` at the repository root: supported
  versions and instructions for reporting a vulnerability
  through a private channel, not as a public issue.
- Added the M10 AC4 documentation package (`TASK-11.4`):
  ADR-0001 and PDR-0001, Mermaid architecture diagrams
  for infrastructure and services, an end-to-end data-flow
  diagram, the security architecture, a threat model for
  all architecture components, a process and component
  description, and a concept document under `docs/`.
- Added the M10 human-acceptance preparation in
  `docs/abnahme.md`: checklist derived from the success
  criteria in `docs/PROJECT.md`, plus a decision template.
  No acceptance decision was taken; that step remains
  with a human. The milestone table now shows M8 and M9
  as completed and M10 as active.
- Added the `calc-backend` SOAP/WSDL/health server and bounded asynchronous
  worker, with PostgreSQL persistence, Redis Streams publication, and graceful
  shutdown.
- `calc-core::soap` adds SOAP 1.1 request parsing with strict namespace,
  field-order, required-field, UUID, and whitespace validation; it rejects
  DOCTYPE/DTD and external entities, limits requests to 64 KiB, and generates
  responses, faults, and WSDL.
- `calc-core` validates operand types, enforces inclusive ±1e12 bounds and at
  most 10 fractional digits, rejects exact `NaN`/`Infinity` tokens, and accepts
  only `+`, `-`, `*`, and `/` operators, with the specified German error
  messages.
- `calc-core` decimal arithmetic backed by `num-bigint`, with exact addition,
  subtraction, and multiplication; division rounds once to 10 decimal places
  using `ROUND_HALF_UP`. Canonical output uses fixed-point notation, strips
  trailing zeros, and normalizes negative zero to `0`.
- `calc-core::otel` adds W3C `traceparent` parsing and rendering
  (`TraceParent::parse`/`Display`) and `SpanLink` derivation from a stored
  backend `traceparent`. Parsing requires lowercase hex, rejects version
  `ff` and all-zero trace/span IDs; version `00` rejects trailing fields,
  while future versions (`> 00`) parse the first four fields and ignore
  trailing fields for forward compatibility.
- Rust workspace skeleton with a root crate and member crates
  `crates/calc-core`, `services/backend`, and `services/frontend`.
- Standalone test workspace in `tests/` with path dependencies and a smoke test.
- Added the `calc-frontend` service implementing the REST API (`POST
  /api/calculate`, `GET /api/history`, `GET /api/health`, `GET /healthz`), a
  SOAP 1.1 client with bounded 64 KiB error-body reads and a testable
  `ChunkSource` seam, a Redis reader (`XREAD COUNT 1 BLOCK 5000`), a PostgreSQL
  history reader, and an OTLP HTTP gateway (256 KiB limit) with a TCP relay on
  port 4317.
- Added the static WebUI under `services/webui/` (`index.html`, `styles.css`,
  `app.js`, `validation.js`, `otel-browser.js`): calculation form with
  client-side decimal validation (comma normalization, at most 10 fractional
  digits, inclusive ±1e12 bound, zero-divisor guard disabling the submit
  button), current-result display, and rendering of the ten most recent
  calculations from `GET /api/history` after `POST /api/calculate`; browser
  OpenTelemetry spans, logs, and the `webui.interaction.duration_ms` gauge are
  POSTed to the OTLP paths.
- Added the WebUI Nginx configuration (`services/webui/nginx.conf` and
  `security-headers.conf`, pinned
  `nginxinc/nginx-unprivileged:1.27.5-alpine-otel` image, listening on port
  8080): security headers including the Content-Security-Policy, `no-store` for
  HTML with a sub-filtered W3C `traceparent` meta element and `no-cache` for
  static assets, `/api/` proxy to `frontend:8000` with a 30 r/s, burst 60
  `nodelay` rate limit (`429` on excess), the exact POST-only OTLP routes
  (`/otel/v1/traces`, `/otel/v1/metrics`, `/otel/v1/logs`) capped at 256 KiB
  with the same limit and tracing disabled, `404` for other `/otel/` paths, and
  a direct `200 ok` `/healthz`.
- Added the remaining Compose infrastructure referenced by `podman-compose.yml`
  — the database and Collector services — so the seven-service stack (`webui`,
  `frontend`, `backend`, `db`, `mq`, `otel-collector`, `oteltui`) on
  `edge_net`/`core_net` can build and run, with only `webui` publishing a host
  port (loopback 8080).
- Added the PostgreSQL database service under `services/db/`: a pinned
  `postgres:16.6-bookworm` image with `pg_otel` built from a pinned commit via
  pgrx 0.19.3 and Rust 1.96.0 (the `rustup` installer is pinned to 1.27.1 and
  verified against its official SHA256 checksum per architecture before
  execution), `shared_preload_libraries=pg_otel` exporting traces and logs to
  `otel-collector:4318` with SQLCommenter enabled, and the `calc_pgdata` named
  volume.
- Added `services/db/01-init.sh` (mounted read-only into
  `/docker-entrypoint-initdb.d/`): it creates the `calculations` table with its
  operator and divisor checks and the `idx_calculations_created_at_desc` index
  exactly as specified, plus the least-privilege collector monitoring role
  granted `pg_monitor`. The monitor password reaches `psql` via `PGPASSWORD` and
  is read in SQL with `\getenv`, not passed as a `--set` process argument.
- `services/db/01-init.sh` now also activates the extension with
  `CREATE EXTENSION IF NOT EXISTS pg_otel;` and rewrites the monitor
  password with an idempotent `ALTER ROLE`, so a changed
  `OTEL_MONITOR_PASSWORD` reaches an already existing role.
- Added the OpenTelemetry Collector configuration under `services/otel/`
  (`otel-collector-config.yaml` plus the versioned runtime overlay
  `runtime/otel-collector-overlay.yaml`, loaded as the second `--config` and
  containing only `${env:…}` placeholders): OTLP gRPC/HTTP receivers on
  4317/4318, PostgreSQL and Redis receivers collecting every 30 s,
  `memory_limiter` (1 s check interval, 128 MiB limit, 32 MiB spike limit),
  `batch` (5 s timeout, 512 batch size), a trace-only `filter/drop_healthz`, the
  health-check extension on 13133, Prometheus telemetry on 8888, and OTLP export
  to `oteltui:4317` with `tls.insecure: true` inside the internal network; the
  `otlphttp/otel_mcp` debug exporter remains defined but is not part of any
  pipeline.
- Completed the Compose container hardening: explicit non-root users for `webui`
  (`101:101`) and `frontend`/`backend` (`10001:10001`); read-only root
  filesystems on `webui`, `frontend`, `backend`, `mq`, `otel-collector`, and
  `oteltui`, with `/tmp` as tmpfs on all of those except the Collector;
  `cap_drop: [ALL]` on all services except `db` and `no-new-privileges`
  everywhere. `db` keeps its named volume and no `cap_drop`, because the
  postgres entrypoint needs CHOWN/SETUID/SETGID to hand over the data directory.
  Redis stays password-protected via `--requirepass` with persistence disabled.
- Added bats coverage for the stack (`tests/unit/compose_stack.bats`,
  `compose_services.bats`, `collector_config.bats`, with helpers in
  `compose_helpers.bash`): topology and exposure, database and Redis services,
  Collector receivers/processors/exporter, hardening and pinned images, secret
  interpolation, and healthchecks and dependencies.
- Added TASK-7 bats coverage (`tests/unit/db_otel.bats`,
  `tests/unit/stack_up.bats`, `tests/unit/db_init_runtime.bats`):
  `pg_otel` extension, monitor role and password rewrite, stale-volume
  fail-fast including the TCP login check, and a real container run of
  the init hook.
- Added multi-stage `Containerfile`s for `services/backend/` and
  `services/frontend/`: pinned `rust:1.100.1` builder and
  `debian:13.8-slim` runtime images, non-root user `10001:10001`,
  `curl` and CA certificates for the Compose healthchecks, and an
  image `HEALTHCHECK` mirroring them (`/healthz` on ports `8001` and
  `8000`, 2 s request timeout). The build context is the repository
  root, as referenced by `podman-compose.yml`.
- Added in-process Rust application telemetry in
  `services/backend/src/telemetry.rs` and
  `services/frontend/src/telemetry.rs` (backend counter/histogram and
  `calculator.compute` span; frontend counter/histogram and
  `frontend.result.consume` span with span link), exposed via `snapshot()`.
  At introduction this telemetry was not exported via OTLP; the export
  added below supersedes that state (see `docs/observability.md`).
- Added the Rust OTLP export in `crates/calc-core/src/otlp.rs`
  (`calc_core::otlp::init`): traces, metrics, and logs are exported via
  OTLP/gRPC to the Collector endpoint from
  `OTEL_EXPORTER_OTLP_ENDPOINT` (Compose default
  `http://otel-collector:4317`); both services start it in `main.rs`
  and forward their in-process telemetry to it.
- Bounded both telemetry span buffers to `SPAN_BUFFER_CAPACITY = 1024`;
  spans dropped at full capacity are counted in `dropped_spans`.
- Added the inactive GitHub Actions preparation in
  `.github/workflows/ci.yml` (jobs `lint`, `unit`, and
  `rust`) mirroring the binding local checks, plus
  `scripts/check-markdownlint.sh` (baseline 22) and
  `scripts/check-relative-links.py` (Python standard
  library only). Without a remote repository the
  workflow cannot run; the local gates remain
  authoritative.

### Changed

- Ergänzte die Host-Berechtigungen für `warden` um `edit`- und
  `write`-Zugriff auf `skills-lock.json` und
  `worktrees/**/skills-lock.json`. Die Änderung wird erst nach einem
  Host-Reload wirksam (`TASK-107`).
- Aktualisierte den Skill `project-manager-backlog` auf die Backlog-CLI 2.0.4
  und richtete Wrapper-, Worktree- und Git-Ablauf an den Projektregeln aus
  (`TASK-106`).
- Split the pre-commit quality checks into `010-lint-and-format` and
  `030-secret-scan`, and renamed the main-commit guard to
  `090-main-commit-guard`.
- Required a `Task:` commit trailer after project startup, except for
  `Role: backlog`; expanded the `warden` write scope to `.github/` and
  `.cursorrules`.
- Added Bash 4.4 guards to `commit-msg/060-role-write-scope`,
  `pre-commit/020-hygiene`, and `pre-commit/050-markdown-links`.
- Updated the Git workflow to synchronize local `main` with `origin/main`,
  including a required `git fetch origin` and
  `git rev-list --left-right --count origin/main...main` check returning
  `0 0` before each new milestone. Feature-branch pushes are part of the
  normal workflow without separate human approval; direct pushes to `main`
  remain blocked. Added a pre-commit guard against direct commits on `main`,
  while allowing merge commits with `MERGE_HEAD`.
- Migrated the per-agent permissions for eight agents from
  `.opencode/oh-my-opencode-slim.json` to native
  `opencode.jsonc` entries under `agents.<id>.permissions`. The lists retain
  their prior contents and order. Removed the obsolete top-level `agent`
  object from `opencode.jsonc` and the per-agent `permission` keys from the
  plugin configuration ahead of oh-my-opencode-slim 3.0.11. The migration is
  covered by `tests/unit/orchestrator_permissions.bats`,
  `tests/unit/smith_proto_scope.bats`, and
  `tests/unit/omo_native_permissions.bats`.
- Granted the `smith` role write access to `proto/` for the gRPC Protobuf
  contract (`TASK-96`).
- Changed the WebUI TLS endpoint and published port from
  `8443` to `8140` (`TASK-91`), within the confirmed
  `8140`–`8149` port block; TLS remains required.
- Added the project label `Rust` to the WebUI masthead (`TASK-90`).
- Documented the decision to replace the internal SOAP contract with gRPC in
  [ADR-0003](docs/adr-0003-grpc-backend.md) (`TASK-86`); implementation
  follows in `TASK-87` and `TASK-88`.
- Corrected `docs/threat-model.md` and
  `docs/security-architecture.md` (trust-boundary section
  including the network and gateway rows) to the M11
  state (`TASK-41`): Rauthy login, roles, per-user history,
  and TLS termination via `step-ca` replace the former
  anonymous, global-history description.
- Changed the WebUI endpoint from `http://localhost:8080`
  to `https://localhost:8443` (`WEBUI_PORT` default
  `8443`, TLS terminated by nginx). Inside the container,
  `8080` remains only for the collector's
  `/nginx_status` scrape.
- Completed milestone M2 (concept and requirements documentation)
  via TASK-3 by human decision after reviewing the existing documents;
  corrected the stale milestone table, M0 closing note, and project
  status in `docs/PROJECT.md`, and removed `docs/index.md` links to
  files that do not exist in this repository.
- Assigned the root file `CLAUDE.md` to the `governance` role's write scope, and
  `skills-lock.json`, `.markdownlint.yaml`, and the example environment file to
  the `warden` role's write scope.
- Extended the `warden` role's write scope to `.github/workflows/` in the
  `060-role-write-scope` hook, `AGENTS.md`, and `docs/workflow.md`, so CI
  workflow files are maintained by `warden`.
- Changed secret delivery in `podman-compose.yml`: removed `env_file:
  config/local-secrets.conf` from all services. Required values are now
  interpolated as `${VAR:?…}` from the startup environment (populated from
  `config/local-secrets.conf` by `scripts/stack-up.sh`), with each service
  receiving only the keys it needs (`db` and `otel-collector` get their
  credentials directly, `mq` only `REDIS_PASSWORD`); `frontend` and `backend`
  build `database_url` and `redis_url` by interpolation instead of receiving the
  raw keys. `scripts/stack-up.sh` no longer generates a plaintext-password
  Collector overlay at runtime, and `.gitignore` now ignores other files under
  `services/otel/runtime/` while keeping the versioned overlay.
- Historical: narrowed the secret-scan fallback in the former
  `.githooks/hooks/pre-commit/010-quality-checks`, since split into
  `pre-commit/010-lint-and-format` and `pre-commit/030-secret-scan`: for the
  assignment heuristic, `${…}` expansions are stripped from the scanned line
  and only values starting with `$` count as references — YAML anchors and
  aliases (`&`, `*`) are not exempt because they can carry literals. The
  known-secret patterns still scan the unchanged line.
- `scripts/run-e2e.sh` now reads the shared secrets from
  `config/local-secrets.conf` in the main checkout (not
  the worktree), requires the login and backend-API
  values instead of silently skipping, and reads
  `WEBUI_PORT` from there (fallback `8140`, HTTPS) for
  the `/api/health` wait and for `E2E_BASE_URL`. The CA
  root for the health wait is fetched from the `step-ca`
  container.
- `OIDC_REDIRECT_URI` and
  `OIDC_POST_LOGOUT_REDIRECT_URI` are now mandatory
  configuration for the frontend BFF; the former
  hardcoded `https://localhost:8443` defaults were
  removed, so a non-default port fails fast instead of
  silently using the wrong redirect target.
- `scripts/stack-up.sh` validates the Compose file with
  `podman-compose config -q` before `up` and aborts without starting
  the stack if it is invalid or cannot be fully interpolated.
- `scripts/stack-up.sh` now fails fast after the health wait if an
  existing `calc_pgdata` volume lacks the `pg_otel` extension or the
  monitor role, or if the monitor login over TCP (`127.0.0.1`) fails;
  the error messages point to `scripts/stack-down.sh --volumes`.
- Hardened `scripts/run-e2e.sh`: it now waits for
  `"collector_healthy":true` before running the suite, serializes
  concurrent runs with an `flock` (shared Compose project and
  `calc_pgdata` volume), cleans up volumes before and after the run
  unless `--keep-up` is given, and warns when teardown fails.
- Aligned `docs/SPECS.md` with the Rust implementation (TASK-9):
  §6 healthchecks now name the `curl` checks from
  `podman-compose.yml`, §7 names the axum services and their
  in-process telemetry instead of FastAPI/ASGI (including the §7
  signal-flow paragraph: no OTLP export of application spans/metrics),
  and §9 describes `scripts/doctor.sh` checking `scripts/cargo.sh` in
  the pinned container instead of a local Python 3.12 environment.
- Expanded the orchestrator's permissions (`TASK-95`, human directive,
  2026-12-26): it may create and edit backlog tasks, set their status, and use
  `git log` for history. The role hook and test gate allow backlog writes only
  within the orchestrator's scope; OpenCode keeps shell access deny-by-default
  except for the patterns `backlog *`, `*backlog.sh*`, `git log*`, and
  `*codemap.mjs*`. These host patterns are a bypassable first boundary, not the
  write-scope enforcement. Before a lane starts, `fast-generic` checks the
  index with `git status`. The orchestrator still does not formulate or
  transcribe other roles' votes.

### Fixed

- Fixed intermittent Robot auth `502` responses by prefetching JWKS when the
  backend starts and running cache fetches independently of request
  cancellation. Cached keys remain available while an expired cache refreshes.
- Added `protobuf-compiler` to the backend builder image for `protoc` during
  tonic/prost code generation. Made `stack-down.sh` read shared secrets from
  the main checkout and provide neutral Compose placeholders, so teardown
  works from a worktree without its own secrets file.
- Acht CodeQL-Alerts behoben (`TASK-33.17`): Der
  Berechnungs-Body von `POST /api/calculate` wird
  typisiert deserialisiert, wobei die Semantik
  doppelter Schlüssel erhalten bleibt; die
  Test-Fixtures für `state`, `nonce` und `challenge`
  entstehen zur Laufzeit zufällig statt als Literale,
  und Assert-Meldungen geben keine Secrets oder
  Debug-Ausgaben mehr aus.
- Fixed the frontend OTLP routes (`/otel/v1/traces`,
  `/otel/v1/metrics`, `/otel/v1/logs`): they now sit
  behind the session check like the calculation and
  history routes. Anonymous requests answer `401` with
  a Bearer challenge before the OTLP handler runs, so
  neither the accepted nor the failed span counters
  move; only `/healthz` and `/api/health` stay open.
- Fixed the WebUI security headers in nginx: the strict
  WebUI CSP is now included per location (static
  delivery and BFF/API paths) instead of at server
  level. Proxied Rauthy responses under `/auth/v1/`
  keep Rauthy's own CSP; only the missing
  `Permissions-Policy` header is added there, because
  two CSP headers would block Rauthy's inline bootstrap
  and proof-of-work worker.
- Fixed quoting in `scripts/stack-up.sh
  --init-local-secrets`: generated values are now written
  with `%q`, so values containing spaces or special
  characters remain exactly one word when the file is
  sourced.
- Confirmed SOAP `202` responses in the frontend client:
  `calc_core::soap::parse_submit_response` now parses
  `SubmitCalculationResponse`, and only HTTP `202` with status
  `accepted` and the submitted `calculation_id` counts as success;
  malformed bodies, other statuses, and foreign IDs are transport
  errors.
- Enforced the OTLP body limit in the frontend extractor itself, so
  every payload over 262144 bytes returns `413` with the verbatim
  detail `OTLP-Payload überschreitet das Limit von 262144 Bytes.`,
  including payloads above the 2 MiB axum default.
- Mapped oversized SOAP bodies in the backend to the specified
  `400` Client fault with `Der SOAP-Request überschreitet das
  erlaubte Größenlimit von 64 KiB.` instead of the axum framework
  `413`, by reading at most one byte over the 64 KiB limit.
- Reported gRPC relay connect failures instead of dropping them
  silently: `run_grpc_relay` returns the error to its caller, where
  `main.rs` logs it; the relay task then ends and is not restarted.
- Capped SOAP error-body reads at 64 KiB and terminated reading at the first
  empty chunk, so keep-alive streams cannot cause unbounded reads or OOM.
- Fixed the pre-push hook message for protected branches: it now asks
  for a feature branch merged locally after green gates instead of
  referencing a pull request, matching the local-only workflow.
- Counted only 2xx Collector responses as accepted in the frontend OTLP
  gateway; non-2xx responses and transport failures now increment
  `failed_spans` instead of the accepted counters.
- Corrected stale documentation in the M8 review (TASK-9): local-only
  merge workflow in `README.md`, milestone statuses in
  `docs/PROJECT.md`, the broken ADR template link, the review vote
  ablation, the missing Robot Framework example directory, the
  `opencode.jsonc` server list, and the installed-skills table;
  furthermore `CLAUDE.md` (pull-request merge corrected to the local
  `git merge --no-ff`), `docs/observability.md` (in-process telemetry
  instead of ASGI spans), `docs/index.md` (Robot Framework example
  marked as absent), and the removed "all documentation in English"
  hints in `README.md` — the documentation in this repository is in
  fact German, so those hints were incorrect.
