use crate::ids::PRODIGAL_SORCERER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Prodigal Sorcerer: {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRODIGAL_SORCERER,
        "Prodigal Sorcerer",
        "{2}{U}",
        &["Human", "Wizard", "Sorcerer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
}
