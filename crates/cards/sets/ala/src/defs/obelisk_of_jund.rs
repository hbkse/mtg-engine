use crate::ids::OBELISK_OF_JUND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green, Red};

// Obelisk of Jund: {T}: Add {B}, {R}, or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_JUND, "Obelisk of Jund", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red, Green]))
}
