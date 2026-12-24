use crate::helpers::*;
use crate::ids::CYTOPLAST_ROOT_KIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cytoplast Root-Kin: Graft 4 (This creature enters with four +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// When this creature enters, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it.
// {2}: Move a +1/+1 counter from target creature you control onto this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYTOPLAST_ROOT_KIN,
        "Cytoplast Root-Kin",
        "{2}{G}{G}",
        &["Elemental", "Mutant"],
        0,
        0,
    )
    .graft(4)
    .with_ability(
        Ability::when_enters(Effect::PutCounters {
            on: Objects::Matching(
                creatures_you_control()
                    .other()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        })
        .with_text("When this creature enters, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::MoveCounters {
                from: Objects::Target(0),
                to: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{2}: Move a +1/+1 counter from target creature you control onto this creature."),
    )
}
