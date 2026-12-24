use crate::helpers::*;
use crate::ids::SHADOWBLOOD_RIDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Shadowblood Ridge: {1}, {T}: Add {B}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHADOWBLOOD_RIDGE, "Shadowblood Ridge")
        .with_ability(one_and_tap_for(ManaType::Black, ManaType::Red))
}
