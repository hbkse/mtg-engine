use crate::ids::HARRIER_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Harrier Griffin: Flying
// At the beginning of your upkeep, tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARRIER_GRIFFIN,
        "Harrier Griffin",
        "{5}{W}",
        &["Griffin"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("At the beginning of your upkeep, tap target creature."),
    )
}
