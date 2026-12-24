use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// An X/X colorless Construct artifact creature token: the effect that
/// creates it sets its size (rule 111.4; `Effect::CreateSizedTokens`).
pub fn token() -> CardDefinition {
    creature("Construct", &[], &["Construct"], 0, 0)
        .star_pt(true, true)
        .also_type(CardType::Artifact)
}
