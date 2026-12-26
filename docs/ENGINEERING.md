# Engineering Standards

## Language

Source code, documentation and commit messages use English.

## Core Principles

- Cross-platform architecture.
- Low resource consumption.
- Explicit error handling.
- Reproducible dependency resolution.
- Separation of concerns.
- No fabricated telemetry.
- No hardcoded operational intervals.
- Backward compatibility through versioned contracts.

## Rust

- Edition 2024.
- Pinned development toolchain.
- Cargo.lock tracked in version control.
- Unsafe code forbidden by default.
- Native API exceptions require explicit review.

## Quality Gates

- cargo fmt --all --check
- cargo check --workspace --locked
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo build --workspace --release --locked

## Testing

Windows and Linux are first-class target platforms.

Offline fixtures do not replace real platform validation.

Tests must distinguish implemented functionality
from placeholders and unsupported capabilities.

## Security

Never commit credentials, private keys, tokens,
production databases or sensitive runtime configuration.

Remote operating system control is outside the V1 scope.

## Development Workflow

Develop on dedicated branches.
Validate changes before merging into main.
Do not force-push shared branches.

## Mandatory Cryptographic Engineering

Security is an architectural requirement.

No production plaintext transport or storage of
sensitive data is permitted.

Cryptographic primitives must come from reviewed
third-party implementations.

Cryptographic placeholders must never be enabled
as production security mechanisms.

Security tests must include negative cases,
identity mismatch, replay, revocation and corruption.
