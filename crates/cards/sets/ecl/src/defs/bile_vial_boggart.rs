use crate::helpers::*;
use crate::ids::BILE_VIAL_BOGGART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bile-Vial Boggart: When this creature dies, put a -1/-1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILE_VIAL_BOGGART,
        "Bile-Vial Boggart",
        "{B}",
        &["Goblin", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().optional()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("When this creature dies, put a -1/-1 counter on up to one target creature."),
    )
}
