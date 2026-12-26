# Pulse One Key Management

Status: Initial design.

## Key Separation

Independent keys or securely derived purpose-specific
keys must protect:

- Server transport identity.
- Device authentication.
- Certificate authority operations.
- Database encryption.
- Configuration encryption.
- Audit data.
- Backup encryption.
- Notification credentials.

## Cryptographic Candidates

- TLS 1.3.
- AES-256-GCM.
- ChaCha20-Poly1305.
- HKDF-SHA-256.
- SHA-256 fingerprints.
- Ed25519 or hardware-supported P-256 identities.
- X25519 or supported TLS key exchange groups.
- Operating-system cryptographic random generation.

Final algorithms and libraries require compatibility
and security qualification.

## Server Key Protection

Prefer TPM-backed or equivalent protected key storage.

The master encryption key must not be stored in
plaintext beside the encrypted database.

Unattended startup requires a qualified key-unsealing
mechanism or an explicitly documented weaker trust model.

Never silently downgrade key protection.

## Mobile Key Protection

Android Keystore and iOS Keychain or Secure Enclave
where supported by the selected algorithms.

Private device keys must not be included in QR codes.

## Lifecycle

- Secure generation.
- Purpose separation.
- Protected storage.
- Rotation.
- Revocation.
- Expiration.
- Encrypted backup.
- Recovery.
- Destruction.

Key rotation must preserve authorized access to
historical encrypted data.

Revocation must invalidate active device authorization.

## Recovery

Recovery procedures must be tested.

Loss of all valid encryption and recovery keys
may result in permanent data loss.
