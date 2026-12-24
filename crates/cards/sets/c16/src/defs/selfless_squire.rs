use crate::ids::SELFLESS_SQUIRE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Selfless Squire: Flash
// When this creature enters, prevent all damage that would be dealt to you this turn.
// Whenever damage that would be dealt to you is prevented, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_SQUIRE,
        "Selfless Squire",
        "{3}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::prevent_damage_to_players(PlayerRef::Controller))
        .with_text("When this creature enters, prevent all damage that would be dealt to you this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::damage_prevented(Who::You),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever damage that would be dealt to you is prevented, put that many +1/+1 counters on this creature."),
    )
}
