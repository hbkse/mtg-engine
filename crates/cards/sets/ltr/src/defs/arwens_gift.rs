use crate::helpers::*;
use crate::ids::ARWENS_GIFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Arwen's Gift: This spell costs {1} less to cast if you control two or more legendary creatures.
// Scry 2, then draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARWENS_GIFT, "Arwen's Gift", "{3}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::creature().supertype(Supertype::Legendary),
                2,
            )),
        })
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(2)]))
}
