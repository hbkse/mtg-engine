use crate::helpers::*;
use crate::ids::DISTORTED_CURIOSITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Distorted Curiosity: Corrupted — This spell costs {2} less to cast if an opponent has three or more poison counters.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTORTED_CURIOSITY, "Distorted Curiosity", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(corrupted()),
        })
        .spell(vec![], Effect::draw(2))
}
