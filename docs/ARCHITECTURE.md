# Pulse One - System Architecture

Status: Foundation design
Version: 0.1.0

## Purpose

Pulse One is a lightweight, self-hosted, cross-platform
infrastructure monitoring and availability platform.

## Components

- pulse-protocol: shared protocol and configuration contracts.
- pulse-collectors: hardware and operating system telemetry.
- pulse-endpoint: monitored machine agent.
- pulse-server: centralized monitoring and incident management.
- Mobile application: remote infrastructure visibility.
- Local server administration: CLI only.

## Technology

- Rust: endpoint, collectors, protocol and server.
- Tokio and Axum: planned asynchronous server runtime.
- SQLCipher: candidate encrypted persistence layer.
- Flutter and Dart: planned mobile application.
- pulse-crypto: shared cryptographic security boundary.

## Communication

Endpoints initiate outbound connections to the server.

The production transport must support authenticated HTTPS.
REST handles structured requests and WebSocket supports
live monitoring and event streaming.

Endpoints do not require publicly exposed inbound ports.

## Independent Data Flows

1. Heartbeat
2. System telemetry
3. Hardware inventory
4. Live telemetry
5. System events

Collection and transmission schedules are independent.

## Availability States

- UNKNOWN
- ONLINE
- DEGRADED
- SUSPECT
- OFFLINE
- RECOVERING
- SHUTDOWN
- SUSPENDED
- MAINTENANCE

Availability decisions use server-side observation timestamps.

Graceful shutdown and suspension events are distinguished
from unexpected communication loss when evidence is available.

## Monitoring Policies

- Always On
- On Demand
- Scheduled

## Security

- Per-node authentication.
- Encrypted production transport.
- Least privilege.
- Read-only operating system monitoring in V1.
- Authenticated configuration changes.
- No secrets committed to source control.

## Scope

This document describes the intended architecture.
It does not imply that these capabilities are implemented.

## Headless Server

The server runs as a background service or daemon.

Local administration is CLI-only.

No web dashboard, browser login, or hosted user account
is required or provided in V1.

The mobile application is the primary graphical interface.

## Connectivity

Supported server addresses:

- Static IPv4 and IPv6.
- DNS hostname.
- Dynamic DNS hostname.
- Private LAN address.
- Optional VPN address.

Direct connectivity requires a reachable server address.

## Authentication

Passwordless device enrollment uses a single-use QR code.

Each authorized device has an independent cryptographic
identity and explicit permissions.

Production transport requires TLS 1.3 and authenticated
device identities.

## Security Architecture

Security is mandatory across all implementation milestones.

See:

- SECURITY.md
- THREAT_MODEL.md
- KEY_MANAGEMENT.md
- PAIRING_PROTOCOL.md
