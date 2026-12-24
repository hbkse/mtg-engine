use crate::helpers::*;
use crate::ids::PYROMANIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pyromania: {1}{R}, Discard a card at random: This enchantment deals 1 damage to any target.
// {1}{R}, Sacrifice this enchantment: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PYROMANIA, "Pyromania", "{2}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::DiscardAtRandom],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text(
                "{1}{R}, Discard a card at random: This enchantment deals 1 damage to any target.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{1}{R}, Sacrifice this enchantment: It deals 1 damage to any target."),
        )
}
