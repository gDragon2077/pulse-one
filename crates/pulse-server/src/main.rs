#![forbid(unsafe_code)]

fn main() {
    println!(
        "{} Server v{} | Protocol {}",
        pulse_protocol::PRODUCT_NAME,
        env!("CARGO_PKG_VERSION"),
        pulse_protocol::PROTOCOL_VERSION
    );
}
