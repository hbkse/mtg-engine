use crate::helpers::*;
use crate::ids::MAGMA_VEIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Magma Vein: {R}, Sacrifice a land: This enchantment deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAGMA_VEIN, "Magma Vein", "{2}{R}")
    .with_ability(Ability::activated(vec![mana("{R}"), Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land))], vec![], Effect::damage(1, DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)))).with_text("{R}, Sacrifice a land: This enchantment deals 1 damage to each creature without flying."))
}
