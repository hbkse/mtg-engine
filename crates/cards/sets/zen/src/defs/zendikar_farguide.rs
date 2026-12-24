use crate::ids::ZENDIKAR_FARGUIDE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Zendikar Farguide: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZENDIKAR_FARGUIDE,
        "Zendikar Farguide",
        "{4}{G}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
