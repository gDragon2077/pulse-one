#![forbid(unsafe_code)]

pub const PROTOCOL_VERSION: u16 = 1;
pub const PRODUCT_NAME: &str = "Pulse One";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_version_is_valid() {
        assert_eq!(PROTOCOL_VERSION, 1);
    }
}
