use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token.
pub fn token() -> CardDefinition {
    creature("The Hollow Sentinel", &[], &["Phyrexian", "Golem"], 3, 3)
        .legendary()
        .also_type(CardType::Artifact)
}
