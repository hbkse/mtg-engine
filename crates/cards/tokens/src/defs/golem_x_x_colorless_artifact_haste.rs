use crate::tokens::creature;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

/// An X/X colorless Golem artifact creature token with haste: the effect
/// that creates it sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Golem", &[], &["Golem"], 0, 0)
        .star_pt(true, true)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Haste])
}
