use criterion::{Criterion, black_box, criterion_group, criterion_main};
use flatdemo_core::{FlatDemoBuilder, FlatDemoView};

fn make_realistic_blocks(count: usize, block_len: usize) -> Vec<Vec<u8>> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..count)
        .map(|b| {
            let mut buf = Vec::with_capacity(block_len);
            for i in 0..block_len {
                // Mix correlated delta-encoded entity telemetry with LCG entropy.
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let byte = if i % 4 == 0 {
                    ((state >> 56) as u8) & 0x0F
                } else if i % 8 == 1 {
                    (b.wrapping_add(i / 64)) as u8
                } else {
                    ((state >> 48) as u8) & 0x3F
                };
                buf.push(byte);
            }
            buf
        })
        .collect()
}

fn bench_zstd_reuse(c: &mut Criterion) {
    let blocks = make_realistic_blocks(32, 4096);
    let mut group = c.benchmark_group("flatdemo_zstd_32x4k");

    // Sanity parity check: reusable Compressor produces identically decompressible blocks.
    let mut builder = FlatDemoBuilder::new(100);
    for blk in &blocks {
        builder.add_block(blk, 0x1, true);
    }
    let container = builder.build();
    let view = FlatDemoView::new(&container).expect("valid container");
    assert_eq!(view.seek_table().len(), blocks.len());
    for (idx, expected) in blocks.iter().enumerate() {
        let desc = &view.seek_table()[idx];
        let start = desc.file_offset as usize;
        let end = start + desc.compressed_size as usize;
        let decompressed = zstd::decode_all(&container[start..end]).expect("decompress");
        assert_eq!(&decompressed, expected, "block {idx} parity mismatch");
    }

    group.bench_function("baseline_encode_all_per_block", |b| {
        b.iter(|| {
            let mut total = 0usize;
            for blk in &blocks {
                let comp = zstd::encode_all(black_box(blk.as_slice()), 3).expect("zstd");
                total += black_box(comp.len());
            }
            black_box(total)
        });
    });

    group.bench_function("optimized_reusable_compressor", |b| {
        b.iter(|| {
            let mut builder = FlatDemoBuilder::new(100);
            for blk in &blocks {
                builder.add_block(black_box(blk.as_slice()), 0x1, true);
            }
            let out = builder.build();
            black_box(out.len())
        });
    });

    group.finish();
}

criterion_group!(benches, bench_zstd_reuse);
criterion_main!(benches);
