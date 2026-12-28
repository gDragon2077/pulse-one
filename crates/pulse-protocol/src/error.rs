use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("unsupported protocol version: {0}")]
    UnsupportedVersion(u16),

    #[error("payload exceeds limit: {actual} bytes, maximum {maximum}")]
    PayloadTooLarge { actual: usize, maximum: usize },

    #[error("invalid identifier")]
    InvalidIdentifier,

    #[error("invalid timestamp")]
    InvalidTimestamp,

    #[error("serialization failed")]
    Serialization(#[source] serde_json::Error),

    #[error("deserialization failed")]
    Deserialization(#[source] serde_json::Error),

    #[error("invalid protocol limit")]
    InvalidLimit,
}
