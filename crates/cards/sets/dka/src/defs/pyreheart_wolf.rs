use crate::helpers::*;
use crate::ids::PYREHEART_WOLF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pyreheart Wolf: Whenever this creature attacks, creatures you control gain menace until end of turn. (They can't be blocked except by two or more creatures.)
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYREHEART_WOLF, "Pyreheart Wolf", "{2}{R}", &["Wolf"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
            )
            .with_text("Whenever this creature attacks, creatures you control gain menace until end of turn."),
        )
        .with_ability(Ability::undying())
}
