# Pulse One Secure Device Pairing

Status: Protocol design, not implemented.

## Enrollment

An authorized local administrator initiates pairing
through the server CLI.

The terminal displays a machine-readable QR code.

## QR Payload

- Protocol version.
- Server UUID.
- Server address and port.
- Server public identity fingerprint.
- Pairing session identifier.
- Cryptographically random 256-bit pairing token.
- Expiration timestamp.

The server defines the authorized device role.

The QR code must not contain a server private key
or a permanent reusable authentication credential.

## Pairing Lifecycle

1. Administrator creates a pairing session.
2. Server generates a short-lived single-use token.
3. Mobile application scans the QR code.
4. Mobile verifies the server cryptographic identity.
5. Mobile generates its own protected key pair.
6. Mobile establishes the protected enrollment channel.
7. Mobile proves possession of its private key.
8. Server validates the enrollment session.
9. Server atomically consumes the pairing token.
10. Server authorizes the new device identity.
11. Subsequent sessions use device authentication.

## Requirements

- Default expiration: 120 seconds.
- Expiration configurable within safe limits.
- Atomic single-use enforcement.
- Rate-limited enrollment attempts.
- Replay protection.
- Explicit authorization scope.
- Device-specific revocation.
- No password authentication.
- No unauthenticated administrative fallback.

Pairing tokens must not appear in persistent logs,
command-line arguments, URLs, or analytics.

## Trust Establishment

The QR fingerprint must be verified against the actual
server identity before transmitting the pairing token.

A certificate or identity mismatch must terminate
the connection.

## Recovery

A lost or compromised device is revoked through
the authorized local server CLI.

A replacement device requires a new pairing session.
