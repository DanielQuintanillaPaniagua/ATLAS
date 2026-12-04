fn main() {
    if let Err(err) = atlas::run() {
        eprintln!("ATLAS no pudo iniciarse: {err}");
        std::process::exit(1);
    }
}
