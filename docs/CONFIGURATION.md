# Configuration Architecture

## Fundamental Principle

Operational values are configurable defaults, not fixed constants.

## Configuration Hierarchy

Highest to lowest priority:

1. Node overrides
2. Monitoring profile
3. Global defaults

## Initial Defaults

| Parameter | Default |
|---|---|
| Heartbeat | 30 seconds |
| System telemetry transmission | 30 seconds |
| Live telemetry | 2 seconds |
| Hardware inventory | Startup and change |
| System events | Immediate |
| Suspect timeout | 60 seconds |
| Offline timeout | 90 seconds |
| Recovery confirmations | 2 |
| Offline reminder | 3600 seconds |

All operational defaults are user-configurable.

## Granular Collectors

Individual collectors support independent enablement
and collection intervals.

Collection frequency is independent of transmission frequency.

Unsupported metrics must be represented as unavailable,
not as fabricated zero values.

## Monitoring Profiles

Built-in profiles are editable.

Users can create, modify and delete custom profiles.

## Configuration Lifecycle

- Desired configuration revision.
- Endpoint validation.
- Applied configuration revision.
- Explicit acknowledgement or rejection.
- Last known good configuration.
- Synchronization after reconnection.

Hot reload is preferred where technically supported.

## Configuration Interfaces

- Mobile application
- CLI
- REST API
- Local TOML configuration

Remote configuration requires authentication and authorization.

## Validation

- Positive and representable intervals.
- Offline timeout greater than suspect timeout.
- Suspect timeout greater than heartbeat interval.
- Explicit warnings for resource-intensive configurations.
- Invalid configurations must not replace valid configurations.

Disabling a collector must not generate a hardware failure.

## Implementation Status

Design only. Implementation begins in milestone M01.

## Secure Configuration

Sensitive server configuration must be encrypted at rest.

Plaintext bootstrap configuration may contain only
non-secret information required to initialize the service.

Local TOML files must not contain private keys,
authentication tokens, or notification credentials.

Remote configuration requires an authorized device identity.

Security parameters must enforce safe minimum requirements.
User-configurable settings must not permit disabling
mandatory production encryption or authentication.
