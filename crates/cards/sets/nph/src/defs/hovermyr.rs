use crate::ids::HOVERMYR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Hovermyr: Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOVERMYR, "Hovermyr", "{2}", &["Myr"], 1, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
}
