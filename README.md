# Pulse One

Pulse One is an open-source, self-hosted infrastructure
monitoring and availability platform.

## Development Status

Pre-alpha. Foundation architecture established.

Monitoring, secure transport, cryptographic persistence
and mobile device pairing are not implemented yet.

Do not deploy the current version in production.

## Architecture

- Cross-platform Windows and Linux endpoints.
- Headless Rust server with CLI administration.
- Android-first mobile application.
- Direct connectivity through IP, DNS or DDNS.
- Passwordless QR-based device enrollment.
- Independent cryptographic device identities.
- Mandatory encrypted transport and sensitive persistence.
- Fully configurable monitoring intervals and profiles.
- No mandatory external cloud account.
- No web administration interface.

## Workspace

| Crate | Responsibility |
|---|---|
| pulse-protocol | Shared communication contracts |
| pulse-crypto | Cryptographic security boundary |
| pulse-collectors | Hardware and OS telemetry |
| pulse-endpoint | Monitored machine agent |
| pulse-server | Central monitoring service |

## Build

Rust 1.101.0 is the pinned development toolchain.

    cargo build --workspace --release --locked

## Qualification

    cargo fmt --all --check
    cargo check --workspace --locked
    cargo test --workspace --locked
    cargo clippy --workspace --all-targets --locked -- -D warnings

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Configuration](docs/CONFIGURATION.md)
- [Engineering](docs/ENGINEERING.md)
- [Security](docs/SECURITY.md)
- [Threat Model](docs/THREAT_MODEL.md)
- [Key Management](docs/KEY_MANAGEMENT.md)
- [Device Pairing](docs/PAIRING_PROTOCOL.md)
- [Roadmap](docs/ROADMAP.md)

## License

MIT
