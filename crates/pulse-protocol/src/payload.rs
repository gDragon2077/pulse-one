use crate::{MessageEnvelope, MessageKind, envelope::EnvelopeError};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PayloadError {
    #[error("invalid message envelope")]
    Envelope(#[from] EnvelopeError),

    #[error("message kind does not match payload")]
    KindMismatch,

    #[error("invalid payload field: {0}")]
    InvalidField(&'static str),
}

/// Implemented by each supported wire payload.
pub trait ProtocolPayload {
    const KIND: MessageKind;

    fn validate_payload(&self) -> Result<(), PayloadError>;
}

impl<T: ProtocolPayload> MessageEnvelope<T> {
    /// Structural and payload validation.
    ///
    /// Does not authenticate the sender or authorize access.
    pub fn validate_typed(&self) -> Result<(), PayloadError> {
        self.validate()?;

        if self.header.kind != T::KIND {
            return Err(PayloadError::KindMismatch);
        }

        self.payload.validate_payload()
    }
}
