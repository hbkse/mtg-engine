use crate::helpers::*;
use crate::ids::GUUL_DRAZ_MUCKLORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Guul Draz Mucklord: When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUUL_DRAZ_MUCKLORD,
        "Guul Draz Mucklord",
        "{2}{B}",
        &["Crocodile"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
