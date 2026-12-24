use crate::ids::DERANGED_WHELP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Deranged Whelp: Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DERANGED_WHELP, "Deranged Whelp", "{1}{R}", &["Wolf"], 2, 1)
        .with_keywords(&[Keyword::Menace])
}
