use crate::helpers::*;
use crate::ids::STRATADON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Stratadon: Domain — This spell costs {1} less to cast for each basic land type among lands you control.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRATADON, "Stratadon", "{10}", &["Beast"], 5, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        // Rule 118.7a: reduces generic mana only.
        .with_ability(Ability::CostsLessBy(domain()))
}
