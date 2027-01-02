fn main() {
    multiversx_sc_meta::cli_main::<openclaw_payments::AbiProvider>()
        .unwrap_or_else(|error| {
            eprintln!("Error generating ABI: {}", error);
            std::process::exit(1);
        });
}
