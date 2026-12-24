use crate::ids::MUNITIONS_ENTHUSIAST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Munitions Enthusiast: Trample
// When this creature dies, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUNITIONS_ENTHUSIAST,
        "Munitions Enthusiast",
        "{1}{R}",
        &["Klingon", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to any target."),
    )
}
