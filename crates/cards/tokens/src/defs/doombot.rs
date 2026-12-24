use crate::tokens::creature;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 3/3 colorless Robot Villain artifact creature token named Doombot".
pub fn token() -> CardDefinition {
    creature("Doombot", &[], &["Robot", "Villain"], 3, 3).also_type(CardType::Artifact)
}
