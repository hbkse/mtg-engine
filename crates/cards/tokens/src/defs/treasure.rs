use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::card::CardDefinition;

/// A Treasure token (rule 111.10a): a colorless Treasure artifact token
/// with "{T}, Sacrifice this token: Add one mana of any color."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Treasure", &["Treasure"]).with_ability(sacrifice_for_mana(1))
}
