use crate::ids::VIASHINO_PYROMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Viashino Pyromancer: When this creature enters, it deals 2 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_PYROMANCER,
        "Viashino Pyromancer",
        "{1}{R}",
        &["Lizard", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text(
            "When this creature enters, it deals 2 damage to target player or planeswalker.",
        ),
    )
}
