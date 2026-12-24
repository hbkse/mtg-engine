use crate::helpers::*;
use crate::ids::BRUSHLAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Brushland: {T}: Add {C}.
// {T}: Add {G} or {W}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(BRUSHLAND, "Brushland")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Green, White]))
}
