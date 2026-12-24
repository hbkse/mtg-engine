use crate::helpers::*;
use crate::ids::PEARL_OF_WISDOM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pearl of Wisdom: This spell costs {1} less to cast if you control an Otter.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PEARL_OF_WISDOM, "Pearl of Wisdom", "{2}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                ObjectFilter::permanent().subtype("Otter").you_control(),
            )),
        })
        .spell(vec![], Effect::draw(2))
}
