use crate::ids::DOCKWORKER_DRONE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dockworker Drone: This creature enters with a +1/+1 counter on it.
// When this creature dies, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCKWORKER_DRONE,
        "Dockworker Drone",
        "{1}{W}",
        &["Robot"],
        1,
        1,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When this creature dies, put its counters on target creature you control."),
    )
}
