use crate::ids::RUSHWOOD_DRYAD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rushwood Dryad: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSHWOOD_DRYAD, "Rushwood Dryad", "{1}{G}", &["Dryad"], 2, 1)
        .with_keywords(&[Keyword::Forestwalk])
}
