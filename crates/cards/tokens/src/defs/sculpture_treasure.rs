use crate::tokens::{creature, sacrifice_for_mana};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// "A 1/1 colorless Sculpture Treasure artifact creature token with '{T},
/// Sacrifice this token: Add one mana of any color.'"
pub fn token() -> CardDefinition {
    creature("Sculpture Treasure", &[], &["Sculpture", "Treasure"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(sacrifice_for_mana(1))
}
