use crate::helpers::*;
use crate::ids::SKELETON_SHIP;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skeleton Ship: When you control no Islands, sacrifice Skeleton Ship.
// {T}: Put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETON_SHIP,
        "Skeleton Ship",
        "{3}{U}{B}",
        &["Skeleton"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Island"),
            )))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no Islands, sacrifice Skeleton Ship."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("{T}: Put a -1/-1 counter on target creature."),
    )
}
