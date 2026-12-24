use crate::ids::SKELETON_ARCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Skeleton Archer: When this creature enters, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETON_ARCHER,
        "Skeleton Archer",
        "{3}{B}",
        &["Skeleton", "Archer"],
        3,
        3,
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
