pub mod ccsds;
pub mod compression;
pub mod constants;
pub mod convolutional;
pub mod differential;
pub mod imaging;
pub mod modulation;
pub mod output;
pub mod reed_solomon;
pub mod scrambler;

pub use constants::*;
#[cfg(feature = "wasm")]
use image::GenericImageView;
use std::path::Path;

/// ConfiguraciÃ³n de codificaciÃ³n LRPT
#[derive(Debug, Clone)]
pub struct LrptConfig {
    pub quality: u8,
    pub scid: u8,
    pub vcid: u8,
    pub apid_ch1: u16,
    pub apid_ch2: u16,
    pub apid_ch3: u16,
    pub telemetry_msumr_id: u8,
    pub ccsds_day: u16,
    pub ccsds_ms: u32,
    pub telemetry_payload: Option<Vec<u8>>,
}

impl Default for LrptConfig {
    fn default() -> Self {
        Self {
            quality: 80,
            scid: 57,
            vcid: 5,
            apid_ch1: 64,
            apid_ch2: 65,
            apid_ch3: 66,
            telemetry_msumr_id: 4,
            ccsds_day: 24938,
            ccsds_ms: 43200000,
            telemetry_payload: None,
        }
    }
}

/// Pipeline completo para codificar 3 canales en muestras I/Q y tramas CADU
pub fn encode_lrpt_channels(
    channels: &[Vec<Vec<u8>>; 3],
    config: &LrptConfig,
) -> (Vec<Vec<u8>>, Vec<(f32, f32)>) {
    let apids = [config.apid_ch1, config.apid_ch2, config.apid_ch3];
    let height = channels[0].len();
    let num_mcu_rows = imaging::mcu_row_count(height);

    let day = config.ccsds_day;
    let ms_of_day = config.ccsds_ms;
    let telemetry_payload = config.telemetry_payload.as_deref();

    let mut all_source_packets: Vec<Vec<u8>> = Vec::new();
    let mut seq_count: u16 = 0;

    let segments_per_line: usize = 14;
    let mcus_per_segment: usize = MCUS_PER_ROW / segments_per_line;

    for mcu_row_idx in 0..num_mcu_rows {
        let timestamp = ms_of_day.wrapping_add((mcu_row_idx as u32).wrapping_mul(500)) % 86_400_000;

        for ch in 0..3 {
            let mcus = imaging::extract_mcu_row(&channels[ch], mcu_row_idx);

            for seg_idx in 0..segments_per_line {
                let start = seg_idx * mcus_per_segment;
                let end = start + mcus_per_segment;

                let compressed = compression::compress_mcu_row(&mcus[start..end], config.quality);

                let packet = ccsds::build_msumr_segment_packet(
                    apids[ch],
                    seq_count,
                    day,
                    timestamp,
                    start as u8,
                    config.quality,
                    &compressed,
                );

                all_source_packets.push(packet);
                seq_count = (seq_count + 1) & 0x3FFF;
            }
        }

        let telemetry = ccsds::build_msumr_telemetry_packet(
            seq_count,
            day,
            timestamp,
            config.telemetry_msumr_id,
            telemetry_payload,
        );
        all_source_packets.push(telemetry);
        seq_count = (seq_count + 1) & 0x3FFF;
    }

    let mut vcdu_builder = ccsds::VcduBuilder::new(config.scid, config.vcid);
    let vcdus = vcdu_builder.multiplex(&all_source_packets);

    let mut encoded_cadus: Vec<Vec<u8>> = Vec::with_capacity(vcdus.len());
    let mut conv_state: u8 = 0;
    let mut nrzm_last_bit: u8 = 0;

    for vcdu in &vcdus {
        let raw_cadu = ccsds::build_cadu(vcdu);
        let diff_cadu = differential::nrzm_encode_bits(&raw_cadu, &mut nrzm_last_bit);
        encoded_cadus.push(convolutional::encode_with_state(
            &diff_cadu,
            &mut conv_state,
        ));
    }

    let iq_samples = modulation::modulate_cadu_stream(&encoded_cadus);
    (encoded_cadus, iq_samples)
}

/// Procesa imÃ¡genes en disco (canal 1, 2 y 3 opcionales, o RGB) y genera salida WAV o RAW I/Q
pub fn process_lrpt_files<P: AsRef<Path>>(
    input_path: P,
    input_ch2: Option<P>,
    input_ch3: Option<P>,
    is_rgb: bool,
    output_wav_path: Option<P>,
    config: Option<LrptConfig>,
) -> Result<Vec<(f32, f32)>, Box<dyn std::error::Error>> {
    let channels = if is_rgb {
        let (r, g, b) = imaging::load_image_rgb(input_path.as_ref())?;
        [r, g, b]
    } else if input_ch2.is_none() && input_ch3.is_none() {
        let ch1 = imaging::load_image(input_path.as_ref())?;
        [ch1.clone(), ch1.clone(), ch1]
    } else {
        let mut ch1 = imaging::load_image(input_path.as_ref())?;
        let mut ch2 = if let Some(ref p) = input_ch2 {
            imaging::load_image(p.as_ref())?
        } else {
            ch1.clone()
        };
        let mut ch3 = if let Some(ref p) = input_ch3 {
            imaging::load_image(p.as_ref())?
        } else {
            ch1.clone()
        };

        let raw_min = ch1.len().min(ch2.len()).min(ch3.len());
        let aligned_min = (raw_min / MCU_SIZE) * MCU_SIZE;

        ch1.truncate(aligned_min);
        ch2.truncate(aligned_min);
        ch3.truncate(aligned_min);

        [ch1, ch2, ch3]
    };

    let cfg = config.unwrap_or_default();
    let (_cadus, iq_samples) = encode_lrpt_channels(&channels, &cfg);

    if let Some(out_p) = output_wav_path {
        output::write_iq_wav(out_p.as_ref(), &iq_samples)?;
    }

    Ok(iq_samples)
}

// -------------------------------------------------------------
// Interfaz C-ABI (para librerÃ­as dinÃ¡micas .dll / .so / FFI C)
// -------------------------------------------------------------
use std::ffi::CStr;
use std::os::raw::c_char;

/// C-ABI entry point to process image files into LRPT baseband I/Q audio.
///
/// # Safety
///
/// The caller must ensure that input_ch1_path is a non-null, valid C string.
/// If input_ch2_path, input_ch3_path, or out_wav_path are non-null, they must also point to valid C strings.
#[no_mangle]
pub unsafe extern "C" fn lrpt_process_files(
    input_ch1_path: *const c_char,
    input_ch2_path: *const c_char,
    input_ch3_path: *const c_char,
    out_wav_path: *const c_char,
    quality: u8,
) -> i32 {
    if input_ch1_path.is_null() {
        return -1;
    }

    let ch1 = match CStr::from_ptr(input_ch1_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };

    let ch2 = if !input_ch2_path.is_null() {
        CStr::from_ptr(input_ch2_path).to_str().ok()
    } else {
        None
    };

    let ch3 = if !input_ch3_path.is_null() {
        CStr::from_ptr(input_ch3_path).to_str().ok()
    } else {
        None
    };

    let out_wav = if !out_wav_path.is_null() {
        CStr::from_ptr(out_wav_path).to_str().ok()
    } else {
        None
    };

    let mut config = LrptConfig::default();
    if quality > 0 && quality <= 100 {
        config.quality = quality;
    }

    match process_lrpt_files(ch1, ch2, ch3, false, out_wav, Some(config)) {
        Ok(_) => 0,
        Err(_) => -3,
    }
}

// -------------------------------------------------------------
// Interfaz WebAssembly (wasm-bindgen)
// -------------------------------------------------------------
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct LrptWasmResult {
    iq_samples_interleaved: Vec<f32>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl LrptWasmResult {
    #[wasm_bindgen(getter)]
    pub fn samples_len(&self) -> usize {
        self.iq_samples_interleaved.len() / 2
    }

    #[wasm_bindgen(getter)]
    pub fn iq_samples(&self) -> Vec<f32> {
        self.iq_samples_interleaved.clone()
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_lrpt_image_bytes(
    img_bytes: &[u8],
    quality: Option<u8>,
) -> Result<LrptWasmResult, JsValue> {
    let img = image::load_from_memory(img_bytes)
        .map_err(|e| JsValue::from_str(&format!("Error decodificando imagen: {}", e)))?;

    let (orig_width, orig_height) = img.dimensions();
    let new_height = (orig_height as f32 * IMAGE_WIDTH as f32 / orig_width as f32) as u32;
    let new_height = ((new_height + MCU_SIZE as u32 - 1) / MCU_SIZE as u32) * MCU_SIZE as u32;

    let resized = img.resize_exact(
        IMAGE_WIDTH as u32,
        new_height,
        image::imageops::FilterType::Lanczos3,
    );
    let grayscale = resized.to_luma8();

    let mut rows = Vec::with_capacity(new_height as usize);
    for y in 0..new_height {
        let mut row = Vec::with_capacity(IMAGE_WIDTH);
        for x in 0..IMAGE_WIDTH as u32 {
            row.push(grayscale.get_pixel(x, y).0[0]);
        }
        rows.push(row);
    }

    let channels = [rows.clone(), rows.clone(), rows];
    let mut config = LrptConfig::default();
    if let Some(q) = quality {
        config.quality = q.clamp(1, 100);
    }

    let (_cadus, iq_samples) = encode_lrpt_channels(&channels, &config);

    let mut interleaved = Vec::with_capacity(iq_samples.len() * 2);
    for (i, q) in iq_samples {
        interleaved.push(i);
        interleaved.push(q);
    }

    Ok(LrptWasmResult {
        iq_samples_interleaved: interleaved,
    })
}
