use crate::helpers::*;
use crate::ids::LUNAR_CONVOCATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Lunar Convocation: At the beginning of your end step, if you gained life this turn, each opponent loses 1 life.
// At the beginning of your end step, if you gained and lost life this turn, create a 1/1 black Bat creature token with flying.
// {1}{B}, Pay 2 life: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LUNAR_CONVOCATION, "Lunar Convocation", "{W}{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                gained_life_this_turn(),
                vec![],
                lose(1, mtg_engine_core::effect::PlayerRef::EachOpponent),
            )
            .with_text("At the beginning of your end step, if you gained life this turn, each opponent loses 1 life."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::All(vec![
                    gained_life_this_turn(),
                    Condition::happened_this_turn(EventFilter::life_lost(Who::You)),
                ]),
                vec![],
                Effect::create_tokens(token("blb", token_ids::BAT_1_1_BLACK), 1),
            )
            .with_text("At the beginning of your end step, if you gained and lost life this turn, create a 1/1 black Bat creature token with flying."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::PayLife(2)],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}{B}, Pay 2 life: Draw a card."),
        )
}
