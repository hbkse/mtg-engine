use crate::ids::SPARKMAGE_APPRENTICE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sparkmage Apprentice: When this creature enters, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARKMAGE_APPRENTICE,
        "Sparkmage Apprentice",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature enters, it deals 1 damage to any target."),
    )
}
