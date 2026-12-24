use crate::helpers::*;
use crate::ids::GOBLIN_CANNON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Goblin Cannon: {2}: This artifact deals 1 damage to any target. Sacrifice this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOBLIN_CANNON, "Goblin Cannon", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(1, DamageTo::Target(0)),
                Effect::sacrifice(Objects::This),
            ]),
        )
        .with_text("{2}: This artifact deals 1 damage to any target. Sacrifice this artifact."),
    )
}
