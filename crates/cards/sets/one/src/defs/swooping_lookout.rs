use crate::ids::SWOOPING_LOOKOUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Swooping Lookout: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWOOPING_LOOKOUT,
        "Swooping Lookout",
        "{W}",
        &["Phyrexian", "Construct"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
