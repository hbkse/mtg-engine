use crate::ids::WILLOW_DRYAD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Willow Dryad: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_DRYAD, "Willow Dryad", "{G}", &["Dryad"], 1, 1)
        .with_keywords(&[Keyword::Forestwalk])
}
