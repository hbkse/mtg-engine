use crate::helpers::*;
use crate::ids::FIRE_NATION_ENGINEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire Nation Engineer: Raid — At the beginning of your end step, if you attacked this turn, put a +1/+1 counter on another target creature or Vehicle you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_ENGINEER,
        "Fire Nation Engineer",
        "{2}{B}",
        &["Human", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .you_control()
                    .other()
                    .any_of(vec![
                        ObjectFilter::creature(),
                        ObjectFilter::permanent().subtype("Vehicle"),
                    ]),
            )],
            plus_one(Objects::Target(0), 1),
        )
        .with_text("Raid — At the beginning of your end step, if you attacked this turn, put a +1/+1 counter on another target creature or Vehicle you control."),
    )
}
