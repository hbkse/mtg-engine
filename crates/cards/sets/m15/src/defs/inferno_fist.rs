use crate::helpers::*;
use crate::ids::INFERNO_FIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inferno Fist: Enchant creature you control
// Enchanted creature gets +2/+0.
// {R}, Sacrifice this Aura: This Aura deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INFERNO_FIST,
        "Inferno Fist",
        "{1}{R}",
        creatures_you_control(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Sacrifice this Aura: This Aura deals 2 damage to any target."),
    )
}
