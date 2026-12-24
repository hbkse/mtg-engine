use crate::helpers::*;
use crate::ids::STORMBIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stormbind: {2}, Discard a card at random: This enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORMBIND, "Stormbind", "{1}{R}{G}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::DiscardAtRandom],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{2}, Discard a card at random: This enchantment deals 2 damage to any target."),
    )
}
