use crate::ids::THUNDERING_CHARIOT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Thundering Chariot: First strike, trample, haste
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDERING_CHARIOT, "Thundering Chariot", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Trample, Keyword::Haste])
        .with_ability(Ability::crew(1))
}
