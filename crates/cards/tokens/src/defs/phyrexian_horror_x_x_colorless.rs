use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// An X/X colorless Phyrexian Horror artifact creature token: the effect that
/// creates it sets its size (rule 111.4; `Effect::sized_tokens`).
pub fn token() -> CardDefinition {
    creature("Phyrexian Horror", &[], &["Phyrexian", "Horror"], 0, 0)
        .also_type(CardType::Artifact)
        .star_pt(true, true)
}
