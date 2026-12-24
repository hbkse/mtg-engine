use crate::helpers::*;
use crate::ids::SERRA_REDEEMER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Serra Redeemer: Flying
// Whenever another creature you control with power 2 or less enters, put two +1/+1 counters on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRA_REDEEMER,
        "Serra Redeemer",
        "{3}{W}{W}",
        &["Angel", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().max_power(2)),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever another creature you control with power 2 or less enters, put two +1/+1 counters on that creature."),
    )
}
