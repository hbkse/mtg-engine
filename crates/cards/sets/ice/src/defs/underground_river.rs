use crate::helpers::*;
use crate::ids::UNDERGROUND_RIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Underground River: {T}: Add {C}.
// {T}: Add {U} or {B}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNDERGROUND_RIVER, "Underground River")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Blue, Black]))
}
