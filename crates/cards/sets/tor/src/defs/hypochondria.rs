use crate::helpers::*;
use crate::ids::HYPOCHONDRIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Hypochondria: {W}, Discard a card: Prevent the next 3 damage that would be dealt to any target this turn.
// {W}, Sacrifice this enchantment: Prevent the next 3 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HYPOCHONDRIA, "Hypochondria", "{1}{W}")
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::DiscardCard], vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(3))).with_text("{W}, Discard a card: Prevent the next 3 damage that would be dealt to any target this turn."))
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::SacrificeThis], vec![TargetSpec::any_target()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(3))).with_text("{W}, Sacrifice this enchantment: Prevent the next 3 damage that would be dealt to any target this turn."))
}
