use crate::ids::ERRANT_EPHEMERON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Errant Ephemeron: Flying
// Suspend 4—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRANT_EPHEMERON,
        "Errant Ephemeron",
        "{6}{U}",
        &["Illusion"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .suspend(4, "{1}{U}")
}
