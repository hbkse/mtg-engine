use crate::ids::FANATICAL_FIREBRAND;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fanatical Firebrand: Haste. {T}, Sacrifice this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANATICAL_FIREBRAND,
        "Fanatical Firebrand",
        "{R}",
        &["Goblin", "Pirate"],
        1,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}, Sacrifice this creature: It deals 1 damage to any target."),
    )
}
