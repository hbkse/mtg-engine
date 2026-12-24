use crate::helpers::*;
use crate::ids::PETER_PARKERS_CAMERA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Peter Parker's Camera: This artifact enters with three film counters on it.
// {2}, {T}, Remove a film counter from this artifact: Copy target activated or triggered ability you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PETER_PARKERS_CAMERA, "Peter Parker's Camera", "{1}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("film"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("film"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::own_stack_ability(false)],
                Effect::CopyAbility { target: Objects::Target(0) },
            )
            .with_text("{2}, {T}, Remove a film counter from this artifact: Copy target activated or triggered ability you control. You may choose new targets for the copy."),
        )
}
