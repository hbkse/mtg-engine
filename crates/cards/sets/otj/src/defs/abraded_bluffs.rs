use crate::helpers::*;
use crate::ids::ABRADED_BLUFFS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Abraded Bluffs: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    desert_tapland(ABRADED_BLUFFS, "Abraded Bluffs", [Red, White])
}
