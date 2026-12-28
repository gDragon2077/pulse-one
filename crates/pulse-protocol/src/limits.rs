use crate::ProtocolError;

pub const DEFAULT_MAX_PAYLOAD_BYTES: usize = 1024 * 1024;
pub const HARD_MAX_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayloadLimit(usize);

impl PayloadLimit {
    pub fn new(bytes: usize) -> Result<Self, ProtocolError> {
        if bytes == 0 || bytes > HARD_MAX_PAYLOAD_BYTES {
            return Err(ProtocolError::InvalidLimit);
        }

        Ok(Self(bytes))
    }

    pub const fn bytes(self) -> usize {
        self.0
    }

    pub fn validate(self, actual: usize) -> Result<(), ProtocolError> {
        if actual > self.0 {
            return Err(ProtocolError::PayloadTooLarge {
                actual,
                maximum: self.0,
            });
        }

        Ok(())
    }
}

impl Default for PayloadLimit {
    fn default() -> Self {
        Self(DEFAULT_MAX_PAYLOAD_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_limit_is_rejected() {
        assert!(PayloadLimit::new(0).is_err());
    }

    #[test]
    fn excessive_limit_is_rejected() {
        assert!(PayloadLimit::new(HARD_MAX_PAYLOAD_BYTES + 1).is_err());
    }

    #[test]
    fn exact_boundary_is_accepted() {
        let limit = PayloadLimit::new(128).unwrap();

        assert!(limit.validate(128).is_ok());
        assert!(limit.validate(129).is_err());
    }
}
