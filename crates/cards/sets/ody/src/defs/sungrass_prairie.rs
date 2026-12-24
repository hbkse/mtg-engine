use crate::helpers::*;
use crate::ids::SUNGRASS_PRAIRIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Sungrass Prairie: {1}, {T}: Add {G}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNGRASS_PRAIRIE, "Sungrass Prairie")
        .with_ability(one_and_tap_for(ManaType::Green, ManaType::White))
}
