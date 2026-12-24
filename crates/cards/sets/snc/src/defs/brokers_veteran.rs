use crate::helpers::*;
use crate::ids::BROKERS_VETERAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Brokers Veteran: When this creature dies, put a shield counter on target creature you control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROKERS_VETERAN,
        "Brokers Veteran",
        "{1}{U}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            put_counters(Objects::Target(0), CounterKind::shield(), 1),
        )
        .with_text("When this creature dies, put a shield counter on target creature you control."),
    )
}
