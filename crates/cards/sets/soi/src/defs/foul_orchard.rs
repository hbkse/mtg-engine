use crate::ids::FOUL_ORCHARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Foul Orchard: This land enters tapped.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FOUL_ORCHARD, "Foul Orchard")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
}
