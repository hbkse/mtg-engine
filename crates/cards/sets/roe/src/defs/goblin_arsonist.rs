use crate::ids::GOBLIN_ARSONIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Arsonist: When this creature dies, you may have it deal 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ARSONIST,
        "Goblin Arsonist",
        "{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::Optional {
                effect: Box::new(Effect::damage(1, 0)),
            },
        )
        .with_text("When this creature dies, you may have it deal 1 damage to any target."),
    )
}
