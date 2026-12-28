use crate::{ProtocolError, limits::PayloadLimit};
use serde::{Serialize, de::DeserializeOwned};
use std::io::{self, Write};

struct BoundedWriter {
    buffer: Vec<u8>,
    maximum: usize,
    rejected_size: Option<usize>,
}

impl BoundedWriter {
    fn new(maximum: usize) -> Self {
        Self {
            buffer: Vec::new(),
            maximum,
            rejected_size: None,
        }
    }
}

impl Write for BoundedWriter {
    fn write(&mut self, input: &[u8]) -> io::Result<usize> {
        let requested = self.buffer.len().saturating_add(input.len());

        if requested > self.maximum {
            self.rejected_size = Some(requested);

            return Err(io::Error::other("serialization payload limit exceeded"));
        }

        self.buffer.extend_from_slice(input);

        Ok(input.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn encode_json<T: Serialize>(value: &T, limit: PayloadLimit) -> Result<Vec<u8>, ProtocolError> {
    let mut writer = BoundedWriter::new(limit.bytes());

    let result = serde_json::to_writer(&mut writer, value);

    if let Some(actual) = writer.rejected_size {
        return Err(ProtocolError::PayloadTooLarge {
            actual,
            maximum: limit.bytes(),
        });
    }

    result.map_err(ProtocolError::Serialization)?;

    Ok(writer.buffer)
}

pub fn decode_json<T: DeserializeOwned>(
    input: &[u8],
    limit: PayloadLimit,
) -> Result<T, ProtocolError> {
    limit.validate(input.len())?;

    serde_json::from_slice(input).map_err(ProtocolError::Deserialization)
}

#[cfg(test)]
mod bounded_tests {
    use super::*;

    #[test]
    fn writer_rejects_excess_before_append() {
        let mut writer = BoundedWriter::new(8);

        writer.write_all(b"12345678").unwrap();

        assert!(writer.write_all(b"9").is_err());
        assert_eq!(writer.buffer.len(), 8);
        assert_eq!(writer.rejected_size, Some(9));
    }

    #[test]
    fn serialization_accepts_exact_boundary() {
        let limit = PayloadLimit::new(4).unwrap();

        let encoded = encode_json(&1234_u32, limit).unwrap();

        assert_eq!(encoded, b"1234");
    }

    #[test]
    fn oversized_serialization_has_structured_error() {
        let limit = PayloadLimit::new(8).unwrap();
        let value = "x".repeat(4096);

        assert!(matches!(
            encode_json(&value, limit),
            Err(ProtocolError::PayloadTooLarge { .. })
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct TestPayload {
        value: u32,
    }

    #[test]
    fn json_roundtrip() {
        let original = TestPayload { value: 42 };
        let limit = PayloadLimit::default();

        let encoded = encode_json(&original, limit).unwrap();
        let decoded: TestPayload = decode_json(&encoded, limit).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn oversized_input_is_rejected_before_parsing() {
        let limit = PayloadLimit::new(8).unwrap();
        let input = vec![b'x'; 9];

        let result = decode_json::<TestPayload>(&input, limit);

        assert!(matches!(result, Err(ProtocolError::PayloadTooLarge { .. })));
    }

    #[test]
    fn oversized_output_is_rejected() {
        let limit = PayloadLimit::new(4).unwrap();

        assert!(encode_json(&TestPayload { value: 42 }, limit).is_err());
    }

    #[test]
    fn malformed_json_is_rejected() {
        assert!(decode_json::<TestPayload>(b"{invalid}", PayloadLimit::default()).is_err());
    }

    #[test]
    fn unknown_fields_are_rejected() {
        assert!(
            decode_json::<TestPayload>(
                br#"{"value":42,"unexpected":true}"#,
                PayloadLimit::default()
            )
            .is_err()
        );
    }

    #[test]
    fn trailing_data_is_rejected() {
        assert!(decode_json::<TestPayload>(br#"{"value":42}{}"#, PayloadLimit::default()).is_err());
    }
}
