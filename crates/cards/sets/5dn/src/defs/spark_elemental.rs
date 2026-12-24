use crate::ids::SPARK_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Spark Elemental: Trample, haste (This creature can deal excess combat damage to the player or planeswalker it's attacking. This creature can attack and {T} as soon as it comes under your control.)
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARK_ELEMENTAL,
        "Spark Elemental",
        "{R}",
        &["Elemental"],
        3,
        1,
    )
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
