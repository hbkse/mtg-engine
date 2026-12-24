use crate::helpers::*;
use crate::ids::BIOGENIC_OOZE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Biogenic Ooze: When this creature enters, create a 2/2 green Ooze creature token.
// At the beginning of your end step, put a +1/+1 counter on each Ooze you control.
// {1}{G}{G}{G}: Create a 2/2 green Ooze creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIOGENIC_OOZE, "Biogenic Ooze", "{3}{G}{G}", &["Ooze"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("rna", token_ids::OOZE_2_2_GREEN),
                1,
            ))
            .with_text("When this creature enters, create a 2/2 green Ooze creature token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::permanent().subtype("Ooze").you_control()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "At the beginning of your end step, put a +1/+1 counter on each Ooze you control.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{G}{G}")],
                vec![],
                Effect::create_tokens(token("rna", token_ids::OOZE_2_2_GREEN), 1),
            )
            .with_text("{1}{G}{G}{G}: Create a 2/2 green Ooze creature token."),
        )
}
