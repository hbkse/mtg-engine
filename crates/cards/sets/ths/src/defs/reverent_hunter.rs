use crate::ids::REVERENT_HUNTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;

// Reverent Hunter: When this creature enters, put a number of +1/+1 counters on it equal to your devotion to green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVERENT_HUNTER,
        "Reverent Hunter",
        "{2}{G}",
        &["Human", "Archer"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Devotion(vec![Color::Green]),
        })
        .with_text("When this creature enters, put a number of +1/+1 counters on it equal to your devotion to green."),
    )
}
