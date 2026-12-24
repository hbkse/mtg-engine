use crate::helpers::*;
use crate::ids::MORTIPHOBIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mortiphobia: {1}{B}, Discard a card: Exile target card from a graveyard.
// {1}{B}, Sacrifice this enchantment: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MORTIPHOBIA, "Mortiphobia", "{1}{B}{B}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::DiscardCard],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{1}{B}, Discard a card: Exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{1}{B}, Sacrifice this enchantment: Exile target card from a graveyard."),
        )
}
