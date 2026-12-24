use crate::helpers::*;
use crate::ids::JACKED_RABBIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Jacked Rabbit: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Whenever this creature attacks, create a number of 1/1 white Rabbit creature tokens equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACKED_RABBIT,
        "Jacked Rabbit",
        "{X}{1}{W}",
        &["Rabbit", "Warrior"],
        1,
        2,
    )
    .ravenous()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("blb", token_ids::RABBIT),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("Whenever this creature attacks, create a number of 1/1 white Rabbit creature tokens equal to this creature's power."),
    )
}
