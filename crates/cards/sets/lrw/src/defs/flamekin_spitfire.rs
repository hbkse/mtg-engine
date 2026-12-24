use crate::helpers::*;
use crate::ids::FLAMEKIN_SPITFIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flamekin Spitfire: {3}{R}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_SPITFIRE,
        "Flamekin Spitfire",
        "{1}{R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{3}{R}: This creature deals 1 damage to any target."),
    )
}
