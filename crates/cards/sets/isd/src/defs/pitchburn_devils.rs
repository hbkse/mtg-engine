use crate::ids::PITCHBURN_DEVILS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pitchburn Devils: When this creature dies, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PITCHBURN_DEVILS,
        "Pitchburn Devils",
        "{4}{R}",
        &["Devil"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("When this creature dies, it deals 3 damage to any target."),
    )
}
