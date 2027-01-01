# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.6.0] - 2026-12-31

### Added

- **`pack-kit` compact discrete entity state (`flatdemo-core::compact_state`)**: added `EntityDiscreteState` / `PackedEntityDiscreteState` (`#[pack(auto)]`, 6 bounded fields packed into 3-byte `odd_int::U24`), delta-in-place HP/weapon splicing (`apply_damage_in_place`, `switch_weapon_in_place`), and 64-byte/32-byte aligned batch Wire↔RAM lift helpers (`pack_entity_tick_into`, `unpack_entity_tick_into`, `pack_entity_tick_aligned`, `unpack_entity_tick_aligned`).
  - Criterion A/B (`compact_wire_ab.rs`, 1,000 ticks × 64 players = 64,000 entity-ticks):
    - Raw wire / RAM footprint: `384,000 B` (`6 B/entity`) → **`192,000 B`** (`3 B/entity`, **−50.0%**).
    - Batch pack (`U24`): **`127.32 µs`** (`502.7 Melem/s`); batch unpack: **`154.06 µs`** (`415.4 Melem/s`); delta-in-place HP damage: **`148.66 µs`** (`430.5 Melem/s`).
    - Honest Zstd trade-off: Zstd-3 on flat `19,552 B` vs packed `26,662 B` (+36.4%) — `pack-kit` `U24` targets uncompressed wire/UDP packets and RAM footprint, not pre-Zstd archives.
- Bumped workspace and internal crate versions from `0.5.0` to `0.6.0`.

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
