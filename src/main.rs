#[tokio::main]
async fn main() {
    if let Err(err) = atlas::run().await {
        eprintln!("ATLAS no pudo iniciarse: {err}");
        std::process::exit(1);
    }
}
