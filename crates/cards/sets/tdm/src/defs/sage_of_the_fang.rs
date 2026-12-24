use crate::helpers::*;
use crate::ids::SAGE_OF_THE_FANG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Sage of the Fang: When this creature enters, put a +1/+1 counter on target creature.
// Renew — {3}{G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on that creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_THE_FANG,
        "Sage of the Fang",
        "{2}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(renew(
        "{3}{G}",
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter_on(Objects::Target(0)),
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        ]),
        "Renew — {3}{G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on that creature. Activate only as a sorcery.",
    ))
}
