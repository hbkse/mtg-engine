use crate::helpers::*;
use crate::ids::THE_UNDERWORLD_COOKBOOK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Underworld Cookbook: {T}, Discard a card: Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {4}, {T}, Sacrifice this artifact: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_UNDERWORLD_COOKBOOK, "The Underworld Cookbook", "{1}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::DiscardCard],
                vec![],
                create_food(),
            )
            .with_text("{T}, Discard a card: Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{4}, {T}, Sacrifice this artifact: Return target creature card from your graveyard to your hand."),
        )
}
