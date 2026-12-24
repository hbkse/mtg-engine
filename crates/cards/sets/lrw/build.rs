//! Writes `src/lib.rs` from the card files in `src/defs/`
//! (`mtg_engine_card_build::shard`).

fn main() {
    mtg_engine_card_build::shard::build();
}
