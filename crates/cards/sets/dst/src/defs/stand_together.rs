use crate::helpers::*;
use crate::ids::STAND_TOGETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Stand Together: Put two +1/+1 counters on target creature and two +1/+1 counters on another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAND_TOGETHER, "Stand Together", "{3}{G}{G}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().different_from_target(0),
        ],
        put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 2),
    )
}
