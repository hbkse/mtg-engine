use crate::ids::LINGERING_TORMENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Lingering Tormentor: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LINGERING_TORMENTOR,
        "Lingering Tormentor",
        "{3}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::persist())
}
