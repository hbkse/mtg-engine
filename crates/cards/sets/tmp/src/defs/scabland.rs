use crate::helpers::*;
use crate::ids::SCABLAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Scabland: This land enters tapped.
// {T}: Add {C}.
// {T}: Add {R} or {W}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCABLAND, "Scabland")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Red, ManaType::White]))
}
