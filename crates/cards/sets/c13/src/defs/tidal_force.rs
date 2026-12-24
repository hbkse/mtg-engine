use crate::ids::TIDAL_FORCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Tidal Force: At the beginning of each upkeep, you may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_FORCE,
        "Tidal Force",
        "{5}{U}{U}{U}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("At the beginning of each upkeep, you may tap or untap target permanent."),
    )
}
