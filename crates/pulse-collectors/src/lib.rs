#![forbid(unsafe_code)]

pub fn platform() -> &'static str {
    std::env::consts::OS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_is_available() {
        assert!(!platform().is_empty());
    }
}
