use crate::ids::SAVAGE_LANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green, Red};

// Savage Lands: This land enters tapped.
// {T}: Add {B}, {R}, or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SAVAGE_LANDS, "Savage Lands")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red, Green]))
}
