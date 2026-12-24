use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::card::CardDefinition;

/// A colorless artifact token named Etherium Cell with "{T}, Sacrifice this
/// artifact: Add one mana of any color."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Etherium Cell", &[]).with_ability(sacrifice_for_mana(1))
}
