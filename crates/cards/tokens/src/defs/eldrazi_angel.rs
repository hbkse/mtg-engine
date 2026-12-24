use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

/// A 4/4 colorless Eldrazi Angel creature token with flying and vigilance.
pub fn token() -> CardDefinition {
    creature("Eldrazi Angel", &[], &["Eldrazi", "Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
