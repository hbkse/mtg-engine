use crate::helpers::*;
use crate::ids::PSIONIC_GIFT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Psionic Gift: Enchant creature
// Enchanted creature has "{T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PSIONIC_GIFT,
        "Psionic Gift",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(attached_has(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    ))
}
