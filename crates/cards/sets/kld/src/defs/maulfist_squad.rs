use crate::ids::MAULFIST_SQUAD;
use mtg_engine_core::ability::{Ability, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;

// Maulfist Squad: Menace
// Fabricate 1 (When this creature enters, put a +1/+1 counter on it or create a 1/1 colorless Servo artifact creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAULFIST_SQUAD,
        "Maulfist Squad",
        "{3}{B}",
        &["Human", "Artificer"],
        3,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(Ability::fabricate(1))
}
