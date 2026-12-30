fn main() {
    multiversx_sc_meta::cli_main::<openclaw_payments::AbiProvider>()
        .unwrap_or_else(|error| {
            eprintln!("ABI generator error: {}", error);
            std::process::exit(1);
        });
}
