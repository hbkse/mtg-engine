use crate::helpers::*;
use crate::ids::CREOSOTE_HEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Creosote Heath: This land enters tapped.
// When this land enters, it deals 1 damage to target opponent.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    desert_tapland(CREOSOTE_HEATH, "Creosote Heath", [Green, White])
}
