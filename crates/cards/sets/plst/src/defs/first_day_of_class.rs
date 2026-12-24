use crate::helpers::*;
use crate::ids::FIRST_DAY_OF_CLASS;
use mtg_engine_core::ability::{Keyword::Haste, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// First Day of Class: Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste until end of turn.
// Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRST_DAY_OF_CLASS, "First Day of Class", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(creatures_you_control()))),
                Effect::seq(vec![
                    plus_one_counter(Objects::Triggering),
                    Effect::gain_keyword(Objects::Triggering, Haste),
                ]),
            ),
            Effect::learn(),
        ]),
    )
}
