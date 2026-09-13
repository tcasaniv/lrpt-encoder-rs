#[cfg(test)]
mod tests {
    use lrpt_encoder::*;

    #[test]
    fn test_constants_and_dimensions() {
        assert_eq!(IMAGE_WIDTH, 1568);
        assert_eq!(MCU_SIZE, 8);
        assert_eq!(MCUS_PER_ROW, 196);
        assert_eq!(CADU_SIZE, 1024);
        assert_eq!(SYMBOL_RATE, 72_000);
        assert_eq!(SAMPLE_RATE, 288_000);
    }

    #[test]
    fn test_encode_dummy_image() {
        let dummy_row = vec![128u8; IMAGE_WIDTH];
        // 8 líneas = 1 fila de MCU
        let rows = vec![dummy_row; 8];
        let channels = [rows.clone(), rows.clone(), rows];

        let config = LrptConfig::default();
        let (cadus, iq_samples) = encode_lrpt_channels(&channels, &config);

        assert!(!cadus.is_empty(), "Deben generarse tramas CADU");
        assert!(!iq_samples.is_empty(), "Deben generarse muestras I/Q");
    }
}
