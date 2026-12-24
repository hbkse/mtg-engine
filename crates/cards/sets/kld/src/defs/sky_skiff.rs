use crate::ids::SKY_SKIFF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sky Skiff: Flying
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKY_SKIFF, "Sky Skiff", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::crew(1))
}
