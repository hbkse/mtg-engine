use crate::helpers::*;
use crate::ids::WINGED_WORDS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Winged Words: This spell costs {1} less to cast if you control a creature with flying.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINGED_WORDS, "Winged Words", "{2}{U}")
        // Rule 601.2f.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
                1,
            )),
        })
        .spell(vec![], Effect::draw(2))
}
