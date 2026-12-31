use crate::helpers::*;
use crate::ids::MABEL_VALLEY_HERO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mabel, Valley Hero: Whenever Mabel or another creature you control enters, put a +1/+1 counter on target creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MABEL_VALLEY_HERO,
        "Mabel, Valley Hero",
        "{1}{R}{W}",
        &["Mouse", "Soldier"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![TargetSpec::object(ObjectFilter::creature().entered_zone_this_turn())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever Mabel or another creature you control enters, put a +1/+1 counter on target creature that entered this turn."),
    )
}
