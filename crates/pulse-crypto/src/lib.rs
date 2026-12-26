#![forbid(unsafe_code)]

//! Cryptographic architecture boundary.
//!
//! No cryptographic operations are implemented yet.
//! Production security must not be inferred from this crate.

pub const CRYPTO_FORMAT_VERSION: u16 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crypto_format_version_is_valid() {
        assert_eq!(CRYPTO_FORMAT_VERSION, 1);
    }
}
