use crate::helpers::*;
use crate::ids::SULTAI_DEVOTEE;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Blue, Green};

// Sultai Devotee: Deathtouch
// {1}: Add {B}, {G}, or {U}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULTAI_DEVOTEE,
        "Sultai Devotee",
        "{1}{G}",
        &["Zombie", "Snake", "Druid"],
        2,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(devotee_mana([Black, Green, Blue]))
}
