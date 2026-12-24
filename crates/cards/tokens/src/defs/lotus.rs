use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::card::CardDefinition;

/// "A colorless artifact token named Lotus with '{T}, Sacrifice this token:
/// Add three mana of any one color.'"
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Lotus", &[]).with_ability(sacrifice_for_mana(3))
}
