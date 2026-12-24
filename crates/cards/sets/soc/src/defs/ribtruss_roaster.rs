use crate::helpers::*;
use crate::ids::RIBTRUSS_ROASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Ribtruss Roaster: Devour 1 (As this creature enters, you may sacrifice any number of creatures. This creature enters with that many +1/+1 counters on it.)
// At the beginning of your end step, create a number of 1/1 black and green Pest creature tokens equal to the number of +1/+1 counters on this creature. They have "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIBTRUSS_ROASTER,
        "Ribtruss Roaster",
        "{4}{G}",
        &["Troll", "Druid"],
        3,
        3,
    )
    .with_ability(Ability::devour(1))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token(
                    "soc",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                // Rule 608.2h: as it last existed if it has left.
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            ),
        )
        .with_text("At the beginning of your end step, create a number of 1/1 black and green Pest creature tokens equal to the number of +1/+1 counters on this creature. They have \"When this token dies, you gain 1 life.\""),
    )
}
