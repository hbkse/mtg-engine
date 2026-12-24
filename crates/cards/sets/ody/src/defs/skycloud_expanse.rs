use crate::helpers::*;
use crate::ids::SKYCLOUD_EXPANSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Skycloud Expanse: {1}, {T}: Add {W}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SKYCLOUD_EXPANSE, "Skycloud Expanse")
        .with_ability(one_and_tap_for(ManaType::White, ManaType::Blue))
}
