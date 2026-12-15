# Security Policy

## Supported Versions

Only the current release line receives security fixes.

| Version | Supported |
| ------- | --------- |
| 0.1.x   | Yes       |
| < 0.1.0 | No        |

Older versions are not supported and will not receive
security fixes.

## Scope

This policy applies to the distributed calculator as a
whole: the Rust core, the backend, frontend, and WebUI
services, and the Podman Compose stack with its database,
message queue, identity provider, development CA for
TLS, and OpenTelemetry Collector.

## Reporting a Vulnerability

Please do not report security vulnerabilities as public
issues. A public report can expose other users before a
fix is available.

The sole reporting channel is GitHub Private
Vulnerability Reporting. Use the Security tab
of this repository
(`mc-chaos/verteilter-taschenrechner-rust`)
and choose "Report a vulnerability" there.

A useful report contains:

1. A precise description of the vulnerability.
2. Reproduction steps or a proof of concept.
3. An assessment of the potential impact.

Reports are acknowledged within 48 hours. After that,
the maintainer agrees a schedule for analysis, fixing,
and disclosure with the reporter.
