use crate::helpers::*;
use crate::ids::SHIVAN_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Shivan Hellkite: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {1}{R}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_HELLKITE,
        "Shivan Hellkite",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}: This creature deals 1 damage to any target."),
    )
}
