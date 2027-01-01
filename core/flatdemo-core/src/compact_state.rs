//! Compact wire-level discrete entity state powered by `pack-kit`.
//!
//! Packs 6 bounded replay state fields (`team`, `stance`, `weapon_slot`, `anim_phase`, `hp`, `armor`)
//! into a 3-byte `odd_int::U24` carrier (`4 * 4 * 16 * 6 * 101 * 101 = 15,668,736 <= 16,777,215`)
//! — 50% smaller than a flat 6-byte `#[repr(C)]` struct — with `O(1)` lazy field reads,
//! 2-cycle delta-in-place HP/weapon splicing, and 64-byte aligned batch Wire↔RAM lifting.

use align_kit::{CacheLineVec, SimdVec};
use pack_kit::{
    Bounded, Pack, PackError, pack_slice_into, pack_to_cacheline_vec, unpack_slice_into,
    unpack_to_simd_vec,
};

/// Unpacked RAM representation of an entity's discrete replay state.
///
/// `#[pack(auto)]` automatically selects Mixed-Radix into a 3-byte `odd_int::U24` carrier
/// because bit-aligned packing requires 25 bits (4 bytes) while the Mixed-Radix product
/// (`15,668,736`) fits in 24 bits (3 bytes).
#[derive(Pack, Debug, Clone, Copy, PartialEq, Eq)]
#[pack(auto)]
pub struct EntityDiscreteState {
    /// Team identifier (`0..=3`: spectator, T, CT, VIP).
    pub team: Bounded<4>,
    /// Movement stance (`0..=3`: stand, crouch, prone, jump).
    pub stance: Bounded<4>,
    /// Active weapon slot (`0..=15`).
    pub weapon_slot: Bounded<16>,
    /// Discrete animation phase (`0..=5`).
    pub anim_phase: Bounded<6>,
    /// Health points (`0..=100`).
    pub hp: Bounded<101>,
    /// Armor points (`0..=100`).
    pub armor: Bounded<101>,
}

const _: () = assert!(core::mem::size_of::<PackedEntityDiscreteState>() == 3);

impl PackedEntityDiscreteState {
    /// Applies non-negative HP damage in-place using 2-cycle Mixed-Radix delta splicing
    /// without unpacking sibling fields.
    #[inline]
    pub fn apply_damage_in_place(&mut self, dmg: u8) {
        let cur = self.hp().get();
        let next = cur.saturating_sub(dmg as u64);
        // SAFETY invariant: `next <= cur < 101`, so `Bounded::new` cannot fail.
        self.set_hp(Bounded::new(next).expect("clamped hp within 0..=100"));
    }

    /// Switches the active weapon slot in-place using delta splicing.
    #[inline]
    pub fn switch_weapon_in_place(&mut self, slot: Bounded<16>) {
        self.set_weapon_slot(slot);
    }
}

/// Batch-packs a tick of unpacked entity states into a preallocated wire slice.
#[inline]
pub fn pack_entity_tick_into(
    src: &[EntityDiscreteState],
    dst: &mut [PackedEntityDiscreteState],
) -> Result<(), PackError> {
    pack_slice_into(src, dst)
}

/// Batch-unpacks a wire tick into a preallocated flat RAM slice.
#[inline]
pub fn unpack_entity_tick_into(
    src: &[PackedEntityDiscreteState],
    dst: &mut [EntityDiscreteState],
) -> Result<(), PackError> {
    unpack_slice_into(src, dst)
}

/// Packs a tick directly into a 64-byte cache-line aligned wire vector (`align-kit`).
#[inline]
pub fn pack_entity_tick_aligned(
    src: &[EntityDiscreteState],
) -> CacheLineVec<PackedEntityDiscreteState> {
    pack_to_cacheline_vec(src)
}

/// Lifts a wire slice into a 32-byte SIMD-aligned RAM vector (`align-kit`).
#[inline]
pub fn unpack_entity_tick_aligned(
    src: &[PackedEntityDiscreteState],
) -> SimdVec<EntityDiscreteState> {
    unpack_to_simd_vec(src)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pack_kit::Packable;

    #[test]
    fn test_entity_discrete_state_pack_splice_and_batch_lift() {
        let mut tick = alloc::vec::Vec::with_capacity(64);
        for i in 0..64u64 {
            tick.push(EntityDiscreteState {
                team: Bounded::new(i % 4).unwrap(),
                stance: Bounded::new((i * 3) % 4).unwrap(),
                weapon_slot: Bounded::new((i * 5) % 16).unwrap(),
                anim_phase: Bounded::new((i * 7) % 6).unwrap(),
                hp: Bounded::new((i * 11) % 101).unwrap(),
                armor: Bounded::new((i * 13) % 101).unwrap(),
            });
        }

        let mut packed = alloc::vec![tick[0].pack(); tick.len()];
        pack_entity_tick_into(&tick, &mut packed).unwrap();

        // Verify delta-in-place HP mutation preserves all 5 sibling fields identically.
        for (orig, p) in tick.iter().zip(packed.iter_mut()) {
            let expected_hp = orig.hp.get().saturating_sub(17);
            p.apply_damage_in_place(17);
            let unpacked = EntityDiscreteState::unpack(*p);
            assert_eq!(unpacked.team, orig.team);
            assert_eq!(unpacked.stance, orig.stance);
            assert_eq!(unpacked.weapon_slot, orig.weapon_slot);
            assert_eq!(unpacked.anim_phase, orig.anim_phase);
            assert_eq!(unpacked.hp.get(), expected_hp);
            assert_eq!(unpacked.armor, orig.armor);
        }

        // Verify 64-byte aligned batch wire vector length & element size (64 * 3 = 192 B)
        let aligned_wire = pack_entity_tick_aligned(&tick);
        assert_eq!(aligned_wire.len(), 64);
        assert_eq!(
            aligned_wire.len() * core::mem::size_of::<PackedEntityDiscreteState>(),
            192
        );
        let simd_ram = unpack_entity_tick_aligned(&packed);
        assert_eq!(simd_ram.len(), 64);
    }
}
