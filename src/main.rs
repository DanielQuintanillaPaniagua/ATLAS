const APP_NAME: &str = "ATLAS";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    println!("================================");
    println!("  {} v{}", APP_NAME, APP_VERSION);
    println!("  Veterinary Management System");
    println!("================================");

    println!("System initialization successful.");
}
