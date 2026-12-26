#![forbid(unsafe_code)]

fn main() {
    println!(
        "{} Endpoint v{} | Protocol {} | Platform {}",
        pulse_protocol::PRODUCT_NAME,
        env!("CARGO_PKG_VERSION"),
        pulse_protocol::PROTOCOL_VERSION,
        pulse_collectors::platform()
    );
}
