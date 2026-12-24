use crate::ids::BRING_LOW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bring Low: Bring Low deals 3 damage to target creature. If that creature has a +1/+1 counter on it, Bring Low deals 5 damage to it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRING_LOW, "Bring Low", "{3}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            },
            Effect::damage(5, 0),
            Effect::damage(3, 0),
        ),
    )
}
