use crate::ids::LOST_SOUL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lost Soul: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOST_SOUL,
        "Lost Soul",
        "{1}{B}{B}",
        &["Spirit", "Minion"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
