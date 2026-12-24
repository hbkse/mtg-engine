use crate::ids::FUNERAL_LONGBOAT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Funeral Longboat: Vigilance
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FUNERAL_LONGBOAT, "Funeral Longboat", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Vigilance])
        .with_ability(Ability::crew(1))
}
