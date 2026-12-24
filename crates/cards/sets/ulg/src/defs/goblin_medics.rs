use crate::ids::GOBLIN_MEDICS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Medics: Whenever this creature becomes tapped, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_MEDICS,
        "Goblin Medics",
        "{2}{R}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever this creature becomes tapped, it deals 1 damage to any target."),
    )
}
