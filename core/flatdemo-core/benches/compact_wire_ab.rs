use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use flatdemo_core::{
    EntityDiscreteState, PackedEntityDiscreteState, pack_entity_tick_into, unpack_entity_tick_into,
};
use pack_kit::{Bounded, Packable};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct FlatEntityDiscreteState {
    team: u8,
    stance: u8,
    weapon_slot: u8,
    anim_phase: u8,
    hp: u8,
    armor: u8,
}

fn generate_realistic_replay_ticks(ticks: usize, players: usize) -> Vec<EntityDiscreteState> {
    let mut out = Vec::with_capacity(ticks * players);
    let mut hp = vec![100u64; players];
    let mut armor = vec![100u64; players];
    for t in 0..ticks {
        for p in 0..players {
            // Realistic slow decay / respawn cadence
            if (t + p * 7) % 53 == 0 {
                hp[p] = hp[p].saturating_sub(14);
                armor[p] = armor[p].saturating_sub(7);
                if hp[p] == 0 {
                    hp[p] = 100;
                    armor[p] = 100;
                }
            }
            out.push(EntityDiscreteState {
                team: Bounded::new((p % 4) as u64).unwrap(),
                stance: Bounded::new(((t / 16 + p) % 4) as u64).unwrap(),
                weapon_slot: Bounded::new(((t / 64 + p * 3) % 16) as u64).unwrap(),
                anim_phase: Bounded::new(((t / 4 + p) % 6) as u64).unwrap(),
                hp: Bounded::new(hp[p]).unwrap(),
                armor: Bounded::new(armor[p]).unwrap(),
            });
        }
    }
    out
}

fn bench_compact_wire_state(c: &mut Criterion) {
    const TICKS: usize = 1_000;
    const PLAYERS: usize = 64;
    const TOTAL: usize = TICKS * PLAYERS; // 64,000 entity-ticks

    let states = generate_realistic_replay_ticks(TICKS, PLAYERS);
    let flat_states: Vec<FlatEntityDiscreteState> = states
        .iter()
        .map(|s| FlatEntityDiscreteState {
            team: s.team.get() as u8,
            stance: s.stance.get() as u8,
            weapon_slot: s.weapon_slot.get() as u8,
            anim_phase: s.anim_phase.get() as u8,
            hp: s.hp.get() as u8,
            armor: s.armor.get() as u8,
        })
        .collect();

    let mut packed = vec![states[0].pack(); TOTAL];
    pack_entity_tick_into(&states, &mut packed).unwrap();

    let mut roundtrip = vec![states[0]; TOTAL];
    unpack_entity_tick_into(&packed, &mut roundtrip).unwrap();
    assert_eq!(roundtrip, states, "pack/unpack parity failed");

    // Measure raw & Zstd-compressed wire sizes
    let flat_bytes: Vec<u8> = flat_states
        .iter()
        .flat_map(|f| [f.team, f.stance, f.weapon_slot, f.anim_phase, f.hp, f.armor])
        .collect();
    let packed_bytes: Vec<u8> = packed
        .iter()
        .flat_map(|p| p.into_raw().to_le_bytes())
        .collect();
    let flat_zstd = zstd::bulk::compress(&flat_bytes, 3).unwrap();
    let packed_zstd = zstd::bulk::compress(&packed_bytes, 3).unwrap();

    eprintln!(
        "\n[flatdemo-core 64k entity-ticks] Raw: flat={} B vs pack-kit={} B (-{:.1}%) | Zstd-3: flat={} B vs pack-kit={} B ({:+.1}%)",
        flat_bytes.len(),
        packed_bytes.len(),
        (1.0 - packed_bytes.len() as f64 / flat_bytes.len() as f64) * 100.0,
        flat_zstd.len(),
        packed_zstd.len(),
        (packed_zstd.len() as f64 / flat_zstd.len() as f64 - 1.0) * 100.0
    );

    let mut group = c.benchmark_group("flatdemo_wire_lift_64k");
    group.throughput(Throughput::Elements(TOTAL as u64));

    group.bench_function("pack_entity_tick_into_u24", |b| {
        b.iter(|| {
            pack_entity_tick_into(black_box(&states), black_box(&mut packed)).unwrap();
        })
    });

    group.bench_function("unpack_entity_tick_into_ram", |b| {
        b.iter(|| {
            unpack_entity_tick_into(black_box(&packed), black_box(&mut roundtrip)).unwrap();
        })
    });

    let mut mut_packed: Vec<PackedEntityDiscreteState> = packed.clone();
    group.bench_function("delta_splice_damage_in_place", |b| {
        b.iter(|| {
            for p in black_box(&mut mut_packed) {
                p.apply_damage_in_place(1);
            }
        })
    });

    group.finish();
}

criterion_group!(benches, bench_compact_wire_state);
criterion_main!(benches);
