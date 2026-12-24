use crate::helpers::*;
use crate::ids::SKYSHROUD_FOREST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Skyshroud Forest: This land enters tapped.
// {T}: Add {C}.
// {T}: Add {G} or {U}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(SKYSHROUD_FOREST, "Skyshroud Forest")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Green, ManaType::Blue]))
}
