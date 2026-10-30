# lrpt-encoder-rs 🛰️📡🦀

Leer esto en: [English](README.md) | [Español](README_es.md)

[![Crates.io](https://img.shields.io/crates/v/lrpt-encoder.svg)](https://crates.io/crates/lrpt-encoder)
[![Docs.rs](https://docs.rs/lrpt-encoder/badge.svg)](https://docs.rs/lrpt-encoder)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/tcasaniv/lrpt-encoder-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/tcasaniv/lrpt-encoder-rs/actions/workflows/ci.yml)

Codificador **Meteor-M N2-4 LRPT** (*Low Rate Picture Transmission*) y modulador digital OQPSK implementado en **Rust**.

Diseñado para generar transmisiones de imágenes satelitales Meteor-M N2-x compatibles con el protocolo CCSDS y demoduladores como [SatDump](https://github.com/SatDump/SatDump) o receptores SDR en tiempo real.

- 🚀 **CLI independiente nativo**: Herramienta de línea de comandos `lrpt-cli` para codificar archivos a WAV (I/Q), archivos binarios o stream vía stdout a SDR (HackRF, etc.).
- 📦 **Crate Rust nativo (`lrpt_encoder`)**: Para integrar el pipeline LRPT directamente en cualquier aplicación Rust.
- 🌐 **WebAssembly (`wasm32-unknown-unknown`)**: Para navegadores y entornos serverless vía `wasm-bindgen`.
- 🔌 **Librería dinámica C (`cdylib` / `.dll` / `.so` / `.dylib`)**: Para llamadas FFI desde Python (`ctypes`/`cffi`), C, C++, Go o C#.

---

## ⚙️ Especificaciones LRPT Meteor-M Implementadas

1. **Preprocesamiento de Imagen:**
   - Dimensiones estándar LRPT: **1568 píxeles** de ancho por canal.
   - Bloques MCU de **8x8 píxeles** (196 MCUs por fila).
   - Soporte de 3 canales individuales (APID 64, 65, 66) o separación de imagen RGB (R=Ch1, G=Ch2, B=Ch3).

2. **Compresión y Empaquetado CCSDS:**
   - Compresión DCT estilo JPEG por MCU con tablas de cuantización parametrizables por calidad (1-100).
   - Paquetes de fuente CCSDS con marcas de tiempo CUC (días y milisegundos del día).
   - Multiplexado VCDU (Virtual Channel Data Unit) con interleaving de canales y telemetría MSU-MR (APID 70).

3. **Codificación de Canal:**
   - **Reed-Solomon (255, 223)**: Código protector de errores entrelazado ($I = 4$).
   - **Pseudo-Randomizer (Scrambler)**: Polinomio estándar CCSDS $1 + x^3 + x^5 + x^7 + x^8$.
   - **NRZ-M (Differential Encoding)**: Para resolución de ambigüedad de fase.
   - **Convolucional FEC**: Tasa $R = 1/2$, longitud de restricción $K = 7$ (polinomios generadores $G_1 = 171_8, G_2 = 133_8$).

4. **Modulación Digital OQPSK:**
   - Tasa de símbolos: **72 ksps** (o 80 ksps configurable).
   - Tasa de muestreo I/Q: **288 kHz** (4 muestras por símbolo).
   - Filtro de pulso: **Root Raised Cosine (RRC)** con roll-off $\alpha = 0.5$.
   - Desfase de medio símbolo ($T_{\text{sym}} / 2 = 2$ muestras) en la rama en cuadratura (Q).

---

## 🛠️ Instalación y Compilación

### Requisitos previos
- [Rust & Cargo](https://rustup.rs/) (versión 1.70 o superior)

### 1. Compilar Ejecutable CLI y Librería Nativa Dinámica
```bash
cargo build --release
```
Artefactos generados en `target/release/`:
- **CLI:** `lrpt-cli` (o `lrpt-cli.exe` en Windows)
- **Librería Dinámica C:** `lrpt_encoder.dll` (Windows), `liblrpt_encoder.so` (Linux) o `liblrpt_encoder.dylib` (macOS)

### 2. Compilar para WebAssembly
```bash
rustup target add wasm32-unknown-unknown
cargo build --lib --target wasm32-unknown-unknown --features wasm --release
```

---

## 🖥️ Uso como CLI

```bash
# 1 imagen: duplicada en los 3 canales a WAV I/Q (288 kHz)
lrpt-cli imagen.png -o senal_lrpt.wav

# 1 imagen a color: separada automáticamente en canales R (ch1), G (ch2) y B (ch3) a WAV I/Q (288 kHz)
lrpt-cli foto_color.png --rgb -o senal_lrpt.wav

# 2 imágenes distintas (ch1=img1, ch2=ch3=img2): recorta a la altura mínima automáticamente a WAV I/Q (288 kHz)
lrpt-cli canal1.png canal2.png -o senal_lrpt.wav

# 3 imágenes distintas (ch1=img1, ch2=img2, ch3=img3): recorta a la altura mínima automáticamente a WAV I/Q (288 kHz)
lrpt-cli canal1.png canal2.png canal3.png -o senal_lrpt.wav

# Streaming directo a SDR (HackRF) por tubería stdout
lrpt-cli imagen.png --stdout --stdout-format int8 | hackrf_transfer -t - -f 137100000 -s 288000 -a 1 -x 32
```

---

## 🦀 Uso como Librería Nativa en Rust

Agrega en tu `Cargo.toml`:
```toml
[dependencies]
lrpt-encoder = "0.1"
```

Ejemplo de código:
```rust
use lrpt_encoder::{process_lrpt_files, LrptConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = LrptConfig::default();
    config.quality = 85;

    let iq_samples = process_lrpt_files(
        "canal1.png",
        Some("canal2.png"),
        Some("canal3.png"),
        false,               // no es rgb
        Some("salida.wav"),  // escribir WAV
        Some(config),
    )?;

    println!("Total de muestras I/Q generadas: {}", iq_samples.len());
    Ok(())
}
```

---

## 🔌 Uso desde C / Python (FFI Dinámica)

Firma expuesta C-ABI:
```c
int32_t lrpt_process_files(
    const char* input_ch1_path,
    const char* input_ch2_path,
    const char* input_ch3_path,
    const char* out_wav_path,
    uint8_t quality
);
```

Ejemplo en **Python** con `ctypes`:
```python
import ctypes

lib = ctypes.CDLL("./target/release/liblrpt_encoder.so") # o lrpt_encoder.dll en Windows
lib.lrpt_process_files.argtypes = [
    ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint8
]
lib.lrpt_process_files.restype = ctypes.c_int32

ret = lib.lrpt_process_files(b"canal1.png", None, None, b"salida_lrpt.wav", 80)
assert ret == 0, "Error en el procesamiento LRPT"
```

---

## 🌐 Uso en WebAssembly (JavaScript / TypeScript)

```javascript
import init, { process_lrpt_image_bytes } from './pkg/lrpt_encoder.js';

await init();

const imgBytes = new Uint8Array(await (await fetch('meteor.jpg')).arrayBuffer());
const result = process_lrpt_image_bytes(imgBytes, 80);

console.log(`Muestras I/Q generadas: ${result.samples_len}`);
const rawFloat32Samples = result.iq_samples; // Float32Array interleaved I, Q, I, Q...
```

---

## 🧪 Pruebas Automatizadas

```bash
cargo test
```

---

## 👤 Autor

**Terry Joel Casani Valencia**
- GitHub: [@tcasaniv](https://github.com/tcasaniv)

---

## 📄 Licencia

Este proyecto está bajo la licencia **GPL-3.0-or-later**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
