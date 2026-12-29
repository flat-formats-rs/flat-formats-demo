# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0] - 2026-12-30

### Changed

- **`align-kit` integration (`flatdemo-core`)**: `FlatDemoBuilder::build` now returns a 64-byte cache-line-aligned `align_kit::CacheLineBuf` and uses `push_zeroes` / `align_to(64)` instead of manual padding math.
- Bumped workspace and internal crate versions from `0.4.0` to `0.5.0`.

## [0.4.0] - 2026-12-29

### Added

- **Opt-in Zstd dictionary support (`flatdemo-core`)**: added `FlatDemoBuilder::with_dictionary` and `FlatDemoDecompressor::with_dictionary` for pre-trained dictionaries on small 4 KiB replay blocks.
  - Criterion A/B (`32 × 4 KiB` realistic telemetry blocks, 16 KiB trained dict, 32-block parity verified):
    - Container size: `102,976 B` → **`91,136 B`** (**−11.5%**).
    - Encode time (incl. per-call context init): `321.8 µs` (`no_dict`) vs `524.2 µs` (`with_dict`) — opt-in trade-off favoring smaller files when storage/bandwidth dominates.

### Changed

- Bumped workspace and internal crate versions from `0.3.0` to `0.4.0`.

## [0.3.0] - 2026-12-29

### Performance

- **Reusable Zstd compression context (`flatdemo-core`)**: stored a reusable `zstd::bulk::Compressor<'static>` inside `FlatDemoBuilder` to eliminate per-block `ZSTD_CCtx` heap allocation and teardown when encoding multi-block `.fld` demo containers.
  - Criterion A/B (`32 × 4 KiB` realistic telemetry blocks, bit-exact roundtrip verified): `4.996 ms` → `294.7 µs` (**16.95× faster**, −94.1%).
- **Reusable Zstd decompression context (`flatdemo-core`)**: added `FlatDemoDecompressor` and `FlatDemoView::decompress_block_into` reusing `ZSTD_DCtx` and caller-owned output `Vec<u8>`.
  - Criterion A/B (`32 × 4 KiB` realistic telemetry blocks, bit-exact parity verified): `158.4 µs` → `128.1 µs` (**1.24× faster**, −19.1%, zero per-block heap allocations).

### Changed

- Bumped workspace and internal crate versions from `0.2.1` to `0.3.0`.
