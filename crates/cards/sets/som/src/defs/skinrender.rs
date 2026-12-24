use crate::helpers::*;
use crate::ids::SKINRENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Skinrender: When this creature enters, put three -1/-1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKINRENDER,
        "Skinrender",
        "{2}{B}{B}",
        &["Phyrexian", "Zombie"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 3),
        )
        .with_text("When this creature enters, put three -1/-1 counters on target creature."),
    )
}
