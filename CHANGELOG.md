# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-29

### Performance

- **Reusable Zstd compression context (`flatdemo-core`)**: stored a reusable `zstd::bulk::Compressor<'static>` inside `FlatDemoBuilder` to eliminate per-block `ZSTD_CCtx` heap allocation and teardown when encoding multi-block `.fld` demo containers.
  - Criterion A/B (`32 × 4 KiB` realistic telemetry blocks, bit-exact roundtrip verified): `4.996 ms` → `294.7 µs` (**16.95× faster**, −94.1%).
- **Reusable Zstd decompression context (`flatdemo-core`)**: added `FlatDemoDecompressor` and `FlatDemoView::decompress_block_into` reusing `ZSTD_DCtx` and caller-owned output `Vec<u8>`.
  - Criterion A/B (`32 × 4 KiB` realistic telemetry blocks, bit-exact parity verified): `158.4 µs` → `128.1 µs` (**1.24× faster**, −19.1%, zero per-block heap allocations).

### Changed

- Bumped workspace and internal crate versions from `0.2.1` to `0.3.0`.
