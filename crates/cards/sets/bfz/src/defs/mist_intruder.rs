use crate::ids::MIST_INTRUDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Mist Intruder: Devoid (This card has no color.)
// Flying
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIST_INTRUDER,
        "Mist Intruder",
        "{1}{U}",
        &["Eldrazi", "Drone"],
        1,
        2,
    )
    .devoid()
    .with_keywords(&[Flying])
    .with_ability(Ability::ingest())
}
