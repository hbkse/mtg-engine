use crate::ids::LOWLAND_TRACKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lowland Tracker: First strike
// Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOWLAND_TRACKER,
        "Lowland Tracker",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::provoke())
}
