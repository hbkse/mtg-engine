use crate::helpers::*;
use crate::ids::SHIVAN_REEF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Shivan Reef: {T}: Add {C}.
// {T}: Add {U} or {R}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHIVAN_REEF, "Shivan Reef")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Blue, Red]))
}
