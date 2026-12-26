# Pulse One Security Architecture

Status: Design requirements, not implemented.

## Mandatory Principles

- Security by design.
- Deny by default.
- Fail closed.
- Least privilege.
- Passwordless authentication.
- Independent device identities.
- No custom cryptographic primitives.
- No mandatory external identity provider.
- No plaintext sensitive persistent data.

## Transport

Production connections require TLS 1.3.

The server identity must be verified before sending
pairing tokens, credentials, or telemetry.

Mutual TLS is the preferred authenticated transport.

TLS early data must be disabled for authenticated
state-changing operations.

No insecure fallback or certificate verification bypass.

## Persistence

Encryption is mandatory for sensitive:

- Telemetry and hardware inventory.
- Process and service history.
- Incidents and audit records.
- Configuration and monitoring profiles.
- Authentication records and device identities.
- Notification credentials and secrets.
- Application logs containing sensitive information.
- Database backups and exports.
- Temporary persistent data.

SQLCipher is the initial database encryption candidate.

Database journals, WAL files, temporary files,
backups and recovery behavior require qualification.

## Runtime

Sensitive data may exist in memory while being processed.

Minimize secret lifetime and unnecessary copies.

Disable or protect crash dumps and sensitive diagnostics.

Never log private keys, pairing tokens, session secrets,
or decrypted credentials.

## Local Administration

Use operating-system access controls.

Linux: protected Unix domain socket.
Windows: protected named pipe.

Local administrative access must not be exposed
as an unauthenticated network interface.

## External Notifications

External notification providers receive no sensitive
infrastructure details by default.

Generic notifications may instruct the mobile client
to retrieve details through an authenticated connection.

## Release Gate

No production release may claim secure operation
without successful security qualification.
