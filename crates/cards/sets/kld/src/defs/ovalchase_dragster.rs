use crate::ids::OVALCHASE_DRAGSTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ovalchase Dragster: Trample, haste
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OVALCHASE_DRAGSTER, "Ovalchase Dragster", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 1)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::crew(1))
}
