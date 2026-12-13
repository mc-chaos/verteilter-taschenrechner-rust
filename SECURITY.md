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
message queue, and OpenTelemetry Collector.

## Reporting a Vulnerability

Please do not report security vulnerabilities as public
issues. A public report can expose other users before a
fix is available.

The primary reporting channel is GitHub Private
Vulnerability Reporting. This project currently has no
remote repository. Once the repository is hosted on
GitHub, use the Security tab of the repository and
choose "Report a vulnerability" there.

Alternatively, contact the repository maintainer directly
through a private channel.

A useful report contains:

1. A precise description of the vulnerability.
2. Reproduction steps or a proof of concept.
3. An assessment of the potential impact.

Reports are acknowledged within 48 hours. After that,
the maintainer agrees a schedule for analysis, fixing,
and disclosure with the reporter.
