use crate::ids::SLASH_PANTHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Slash Panther: ({R/P} can be paid with either {R} or 2 life.)
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLASH_PANTHER,
        "Slash Panther",
        "{4}{R/P}",
        &["Phyrexian", "Cat"],
        4,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
}
