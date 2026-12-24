use crate::helpers::*;
use crate::ids::DERANGED_OUTCAST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deranged Outcast: {1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DERANGED_OUTCAST,
        "Deranged Outcast",
        "{1}{G}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Human")),
            ],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("{1}{G}, Sacrifice a Human: Put two +1/+1 counters on target creature."),
    )
}
