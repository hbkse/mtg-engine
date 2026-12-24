use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};

/// "A 2/1 colorless Robot Hero artifact creature token with flying".
pub fn token() -> CardDefinition {
    creature("Robot Hero", &[], &["Robot", "Hero"], 2, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying])
}
