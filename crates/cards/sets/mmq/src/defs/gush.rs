use crate::helpers::*;
use crate::ids::GUSH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gush: You may return two Islands you control to their owner's hand rather than pay this spell's mana cost.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUSH, "Gush", "{4}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ReturnMatching {
                filter: ObjectFilter::permanent().subtype("Island").you_control(),
                count: 2,
            }],
            spend_only_mana_from: None,
        })
        .spell(vec![], Effect::draw(2))
}
