use crate::helpers::*;
use crate::ids::FOCUS_THE_MIND;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Focus the Mind: This spell costs {2} less to cast if you've cast another spell this turn.
// Draw three cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOCUS_THE_MIND, "Focus the Mind", "{4}{U}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                ObjectFilter::spell(),
            ))),
        })
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)]))
}
