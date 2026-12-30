fn main() {
    multiversx_sc_meta::cli_main::<openclaw_payments::AbiProvider>()
        .expect("Failed to run ABI generator");
}
