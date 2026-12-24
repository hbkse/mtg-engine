use crate::ids::AIR_RESPONSE_UNIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Air Response Unit: Flying, vigilance
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AIR_RESPONSE_UNIT, "Air Response Unit", "{2}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(Ability::crew(1))
}
