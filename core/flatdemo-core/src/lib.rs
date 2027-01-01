//! # `flatdemo-core`
//!
//! Universal tick-based game replay container with $O(1)$ arbitrary tick seeking.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod compact_state;
pub mod header;
pub mod reader;
pub mod state;
#[cfg(feature = "builder")]
pub mod writer;

pub use compact_state::{
    EntityDiscreteState, PackedEntityDiscreteState, pack_entity_tick_aligned,
    pack_entity_tick_into, unpack_entity_tick_aligned, unpack_entity_tick_into,
};
pub use header::{
    ChannelType, FLATDEMO_MAGIC, FLATDEMO_VERSION, FlatDemoHeader, SeekBlockDesc,
    TICKS_PER_SEEK_BLOCK,
};
#[cfg(feature = "zstd")]
pub use reader::FlatDemoDecompressor;
pub use reader::{FlatDemoError, FlatDemoView};
pub use state::{EntityTransformRecord, SubTickUserCmd};
#[cfg(feature = "builder")]
pub use writer::FlatDemoBuilder;
