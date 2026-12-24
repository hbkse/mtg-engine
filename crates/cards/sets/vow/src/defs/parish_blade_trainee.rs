use crate::helpers::creatures_you_control;
use crate::ids::PARISH_BLADE_TRAINEE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Parish-Blade Trainee: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// When this creature dies, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARISH_BLADE_TRAINEE,
        "Parish-Blade Trainee",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::training())
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When this creature dies, put its counters on target creature you control."),
    )
}
