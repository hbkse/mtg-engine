use crate::ids::TOMBSTALKER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Tombstalker: Flying
// Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOMBSTALKER, "Tombstalker", "{6}{B}{B}", &["Demon"], 5, 5)
        .with_keywords(&[Keyword::Flying, Keyword::Delve])
}
