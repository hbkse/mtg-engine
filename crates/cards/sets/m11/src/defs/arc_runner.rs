use crate::ids::ARC_RUNNER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Arc Runner: Haste (This creature can attack and {T} as soon as it comes under your control.)
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARC_RUNNER,
        "Arc Runner",
        "{2}{R}",
        &["Elemental", "Ox"],
        5,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
