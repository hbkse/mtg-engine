use crate::helpers::*;
use crate::ids::FISK_TOWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Fisk Tower: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    gain_land(FISK_TOWER, "Fisk Tower", [White, Black])
}
