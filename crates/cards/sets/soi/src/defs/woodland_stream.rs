use crate::ids::WOODLAND_STREAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Woodland Stream: This land enters tapped.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(WOODLAND_STREAM, "Woodland Stream")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
