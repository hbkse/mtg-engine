use crate::helpers::*;
use crate::ids::BLAZING_HELLHOUND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Blazing Hellhound: {1}, Sacrifice another creature: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_HELLHOUND,
        "Blazing Hellhound",
        "{2}{B}{R}",
        &["Elemental", "Dog"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, Sacrifice another creature: This creature deals 1 damage to any target."),
    )
}
