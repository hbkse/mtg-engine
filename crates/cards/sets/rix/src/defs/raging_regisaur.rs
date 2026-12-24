use crate::ids::RAGING_REGISAUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Raging Regisaur: Whenever this creature attacks, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGING_REGISAUR,
        "Raging Regisaur",
        "{2}{R}{G}",
        &["Dinosaur"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever this creature attacks, it deals 1 damage to any target."),
    )
}
