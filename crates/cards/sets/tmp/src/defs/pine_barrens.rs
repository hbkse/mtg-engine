use crate::helpers::*;
use crate::ids::PINE_BARRENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Pine Barrens: This land enters tapped.
// {T}: Add {C}.
// {T}: Add {B} or {G}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(PINE_BARRENS, "Pine Barrens")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Black, ManaType::Green]))
}
