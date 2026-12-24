use crate::ids::MUDBUTTON_TORCHRUNNER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mudbutton Torchrunner: When this creature dies, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUDBUTTON_TORCHRUNNER,
        "Mudbutton Torchrunner",
        "{2}{R}",
        &["Goblin", "Warrior"],
        1,
        1,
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
