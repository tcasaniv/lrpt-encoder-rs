# lrpt-encoder-rs 🛰️📡🦀

Read this in: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/lrpt-encoder.svg)](https://crates.io/crates/lrpt-encoder)
[![Docs.rs](https://docs.rs/lrpt-encoder/badge.svg)](https://docs.rs/lrpt-encoder)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/lrpt-encoder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/lrpt-encoder-rs/actions/workflows/ci.yml)

High-performance **Meteor-M N2-4 LRPT** (*Low Rate Picture Transmission*) encoder and digital OQPSK baseband modulator implemented in **Rust**.

Engineered to synthesize Russian Meteor-M N2-x weather satellite transmissions fully compliant with the CCSDS space data communications protocol and compatible with demodulation software such as [SatDump](https://github.com/SatDump/SatDump) or real-time SDR receivers.

- 🚀 **Standalone Native CLI (`lrpt-cli`)**: Command-line utility to encode images into WAV (I/Q), raw binary files, or stream directly via stdout to SDR hardware (HackRF, PlutoSDR, USRP).
- 📦 **Native Rust Crate (`lrpt_encoder`)**: Pure Rust library ready to integrate into your space communications pipelines.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: In-browser and edge execution via `wasm-bindgen`.
- 🔌 **Dynamic C Library (`cdylib` / `.dll` / `.so` / `.dylib`)**: C-ABI FFI bindings for Python (`ctypes`/`cffi`), C, C++, Go, and C#.

---

## ⚙️ Features & Technical Specifications

1. **Image Preprocessing:**
   - Standard LRPT dimensions: **1568 pixels** per channel width.
   - MCU segmentation into **8x8 pixel** blocks (196 MCUs per image row).
   - Support for 3 distinct APID channels (APID 64, 65, 66) or automatic color image decomposition (R=Ch1, G=Ch2, B=Ch3).

2. **CCSDS Compression and Packetization:**
   - MCU-level JPEG-style Discrete Cosine Transform (DCT) compression with parametric quality scaling (1–100).
   - CCSDS Source Packet generation featuring CCSDS Unsegmented Time Code (CUC) timestamps.
   - Virtual Channel Data Unit (VCDU) multiplexing with channel interleaving and MSU-MR telemetry frames (APID 70).

3. **Channel Coding:**
   - **Reed-Solomon (255, 223)**: Dual-interleaved forward error correction ($I = 4$).
   - **Pseudo-Randomizer (Scrambler)**: CCSDS standard generator polynomial $1 + x^3 + x^5 + x^7 + x^8$.
   - **NRZ-M (Differential Encoding)**: Preserves bitstream continuity and resolves phase ambiguities.
   - **Convolutional FEC**: Rate $R = 1/2$, constraint length $K = 7$ (generator polynomials $G_1 = 171_8, G_2 = 133_8$).

4. **Digital OQPSK Modulation:**
   - Symbol rate: **72 ksps** (or configurable 80 ksps).
   - I/Q sample rate: **288 kHz** (4 samples per symbol).
   - Pulse shaping: **Root Raised Cosine (RRC)** with roll-off factor $\alpha = 0.5$.
   - Half-symbol offset ($T_{\text{sym}} / 2 = 2$ samples) on the quadrature (Q) branch.

---

## 🛠️ Installation & Building

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (version 1.70 or later)

### 1. Build CLI and Dynamic C Library
```bash
cargo build --release
```
Artifacts located in `target/release/`:
- **CLI:** `lrpt-cli` (or `lrpt-cli.exe` on Windows)
- **Shared C Library:** `lrpt_encoder.dll` (Windows), `liblrpt_encoder.so` (Linux), or `liblrpt_encoder.dylib` (macOS)

### 2. Build for WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ CLI Usage

```bash
# Duplicate 1 image across all 3 channels to WAV I/Q (288 kHz)
lrpt-cli image.png -o lrpt_signal.wav

# Color image: automatically split into R (ch1), G (ch2), and B (ch3) channels
lrpt-cli color_photo.png --rgb -o lrpt_signal.wav

# 2 distinct images (ch1=img1, ch2=ch3=img2): auto-crops to minimum height
lrpt-cli channel1.png channel2.png -o lrpt_signal.wav

# 3 distinct images (ch1=img1, ch2=img2, ch3=img3): auto-crops to minimum height
lrpt-cli channel1.png channel2.png channel3.png -o lrpt_signal.wav

# Direct real-time streaming to HackRF via stdout pipe
lrpt-cli image.png --stdout --stdout-format int8 | hackrf_transfer -t - -f 137100000 -s 288000 -a 1 -x 32
```

---

## 🦀 Using as a Rust Crate

Add to your `Cargo.toml`:
```toml
[dependencies]
lrpt-encoder = "0.1"
```

Rust usage example:
```rust
use lrpt_encoder::{process_lrpt_files, LrptConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = LrptConfig::default();
    config.quality = 85;

    let iq_samples = process_lrpt_files(
        "channel1.png",
        Some("channel2.png"),
        Some("channel3.png"),
        false,               // not rgb
        Some("output.wav"),  // write WAV
        Some(config),
    )?;

    println!("Synthesized {} complex I/Q samples", iq_samples.len());
    Ok(())
}
```

---

## 🔌 C / Python Integration (FFI)

Exported C-ABI function signature:
```c
int32_t lrpt_process_files(
    const char* input_ch1_path,
    const char* input_ch2_path,
    const char* input_ch3_path,
    const char* out_wav_path,
    uint8_t quality
);
```

Python call with `ctypes`:
```python
import ctypes

lib = ctypes.CDLL("./target/release/liblrpt_encoder.so") # or lrpt_encoder.dll on Windows
lib.lrpt_process_files.argtypes = [
    ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint8
]
lib.lrpt_process_files.restype = ctypes.c_int32

res = lib.lrpt_process_files(b"channel1.png", None, None, b"lrpt_output.wav", 80)
assert res == 0, "Failed to process LRPT image"
```

---

## 🌐 WebAssembly Usage (JavaScript / TypeScript)

```javascript
import init, { process_lrpt_image_bytes } from './pkg/lrpt_encoder.js';

await init();

const imgBytes = new Uint8Array(await (await fetch('meteor.jpg')).arrayBuffer());
const result = process_lrpt_image_bytes(imgBytes, 80);

console.log(`Generated complex samples: ${result.samples_len}`);
const rawFloat32Samples = result.iq_samples; // Float32Array interleaved I, Q, I, Q...
```

---

## 🧪 Running Tests

```bash
cargo test
```

---

## 👤 Author

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 License

This project is licensed under the **GNU General Public License v3.0 or later** ([GPL-3.0-or-later](LICENSE)).
