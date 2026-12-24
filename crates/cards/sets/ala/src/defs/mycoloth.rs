use crate::helpers::*;
use crate::ids::MYCOLOTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Mycoloth: Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
// At the beginning of your upkeep, create a 1/1 green Saproling creature token for each +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYCOLOTH, "Mycoloth", "{3}{G}{G}", &["Fungus"], 4, 4)
        .with_ability(Ability::devour(2))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ala", token_ids::SAPROLING),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                ),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 green Saproling creature token for each +1/+1 counter on this creature."),
        )
}
