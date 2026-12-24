use crate::ids::THUNDERSTEEL_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Thundersteel Colossus: Trample, haste
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDERSTEEL_COLOSSUS, "Thundersteel Colossus", "{7}")
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 7)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::crew(2))
}
