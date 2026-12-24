use crate::ids::DUSK_LEGION_DREADNOUGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dusk Legion Dreadnought: Vigilance
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DUSK_LEGION_DREADNOUGHT, "Dusk Legion Dreadnought", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 6)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::crew(2))
}
