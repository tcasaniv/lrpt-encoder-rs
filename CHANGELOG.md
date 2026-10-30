# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-10-30

### Added
- Meteor-M N2-4 LRPT (Low Rate Picture Transmission) image processor and encoder (1568 pixels wide, 8x8 MCU blocks).
- Full CCSDS compliant packetization and source packet creation with CUC timestamps.
- Virtual Channel Data Unit (VCDU) multiplexer with MSU-MR telemetry frames (APID 70).
- Dual Reed-Solomon (255, 223) error correction encoding with dual-interleaving.
- Standard CCSDS pseudo-random scrambler and NRZ-M differential encoder.
- Rate 1/2 constraint length 7 convolutional encoder with polynomials (171, 133).
- OQPSK root-raised-cosine (RRC) digital baseband I/Q modulator (72 kbps / 80 kbps).
- Multi-target compilation support:
  - Standalone command-line interface (`lrpt-cli`).
  - Native Rust crate (`lrpt_encoder`).
  - WebAssembly module (`wasm32-unknown-unknown` with `wasm-bindgen`).
  - C-compatible dynamic library (`cdylib` / `.dll` / `.so` / `.dylib`).
- Real-time stdout streaming compatible with HackRF and SDR tools.
- Comprehensive test suite covering CCSDS, RS, Viterbi/Convolutional, and OQPSK modulation.
