use crate::ids::OPULENT_PALACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, Green};

// Opulent Palace: This land enters tapped.
// {T}: Add {B}, {G}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(OPULENT_PALACE, "Opulent Palace")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green, Blue]))
}
