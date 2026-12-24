use crate::helpers::*;
use crate::ids::CANYON_CRAB;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Canyon Crab: {1}{U}: This creature gets +2/-2 until end of turn.
// At the beginning of your end step, if you haven't cast a spell from your hand this turn, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANYON_CRAB, "Canyon Crab", "{1}{U}", &["Crab"], 0, 5)
        .with_ability(
            Ability::activated(vec![mana("{1}{U}")], vec![], Effect::pump_self(2, -2))
                .with_text("{1}{U}: This creature gets +2/-2 until end of turn."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                no_spell_from_hand_this_turn(),
                vec![],
                Effect::seq(vec![Effect::draw(1), discard(1)]),
            )
            .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn, draw a card, then discard a card."),
        )
}
