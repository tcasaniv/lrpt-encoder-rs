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

    #[test]
    fn test_different_heights_cropping() {
        // ch1: 24 líneas (3 MCUs), ch2: 18 líneas (debe alinearse a 16 px = 2 MCUs), ch3: 32 líneas
        let ch1 = vec![vec![100u8; IMAGE_WIDTH]; 24];
        let ch2 = vec![vec![150u8; IMAGE_WIDTH]; 18];
        let ch3 = vec![vec![200u8; IMAGE_WIDTH]; 32];

        let raw_min = ch1.len().min(ch2.len()).min(ch3.len());
        let aligned_min = (raw_min / MCU_SIZE) * MCU_SIZE;
        assert_eq!(aligned_min, 16);

        let mut c1 = ch1.clone();
        let mut c2 = ch2.clone();
        let mut c3 = ch3.clone();
        c1.truncate(aligned_min);
        c2.truncate(aligned_min);
        c3.truncate(aligned_min);

        assert_eq!(c1.len(), 16);
        assert_eq!(c2.len(), 16);
        assert_eq!(c3.len(), 16);

        let channels = [c1, c2, c3];
        let config = LrptConfig::default();
        let (cadus, iq_samples) = encode_lrpt_channels(&channels, &config);

        assert!(!cadus.is_empty());
        assert!(!iq_samples.is_empty());
    }
}
