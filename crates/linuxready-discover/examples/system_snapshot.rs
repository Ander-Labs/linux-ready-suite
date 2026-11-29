//! Print a redaction-safe, structured snapshot of OS metadata from the local host.
fn main() {
    let result = linuxready_discover::collect_system();
    println!(
        "{}",
        serde_json::to_string_pretty(&result).expect("serialize discovery result")
    );
}
