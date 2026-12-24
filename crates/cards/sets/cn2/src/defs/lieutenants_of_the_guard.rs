use crate::helpers::*;
use crate::ids::LIEUTENANTS_OF_THE_GUARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Lieutenants of the Guard: Council's dilemma — When this creature enters, starting with you, each player votes for strength or numbers. Put a +1/+1 counter on this creature for each strength vote and create a 1/1 white Soldier creature token for each numbers vote.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIEUTENANTS_OF_THE_GUARD,
        "Lieutenants of the Guard",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::vote(&["strength", "numbers"]),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::votes(0),
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("cn2", token_ids::SOLDIER_1_1_WHITE),
                Amount::votes(1),
            ),
        ]))
        .with_text("Council's dilemma — When this creature enters, starting with you, each player votes for strength or numbers. Put a +1/+1 counter on this creature for each strength vote and create a 1/1 white Soldier creature token for each numbers vote."),
    )
}
