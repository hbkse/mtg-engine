use crate::ids::ARADARA_EXPRESS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Aradara Express: Menace
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARADARA_EXPRESS, "Aradara Express", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(8, 6)
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::crew(4))
}
