# Pulse One Threat Model

Status: Initial design.

## Protected Assets

- Server and device private keys.
- Infrastructure telemetry.
- Device inventory and network information.
- Configuration and credentials.
- Historical incidents and audit records.
- Encrypted backups.

## Threats

| Threat | Required mitigation |
|---|---|
| Network interception | TLS 1.3 |
| Server impersonation | Verified server identity |
| Unauthorized device | Cryptographic authentication |
| Pairing token theft | Short lifetime and single use |
| Replay attack | Nonces and replay protection |
| Stolen phone | Device-specific revocation |
| Stolen storage | Encrypted persistence |
| Database tampering | Authenticated integrity checks |
| Unauthorized configuration | Authorization and auditing |
| Credential leakage | Protected key storage |
| Request flooding | Rate and resource limits |
| Malformed protocol data | Strict bounded parsing |
| Dependency compromise | Dependency review and auditing |
| Unauthorized local access | Operating-system ACLs |

## Trust Boundaries

1. Mobile application to server.
2. Endpoint to server.
3. Server process to persistent storage.
4. Local CLI to server service.
5. Server to external notification provider.
6. Backup and recovery environment.

## Limitations

A compromised privileged operating system can access
data available to a running server process.

Encryption at rest does not protect data from every
attack against an unlocked and compromised server.

Network metadata, packet timing and traffic volume
cannot be completely concealed by TLS.

Availability against unlimited denial-of-service
attacks cannot be guaranteed.
