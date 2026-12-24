use crate::helpers::*;
use crate::ids::SAPRAZZAN_BAILIFF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Saprazzan Bailiff: When this creature enters, exile all artifact and enchantment cards from all graveyards.
// When this creature leaves the battlefield, return all artifact and enchantment cards from all graveyards to their owners' hands.
pub fn card() -> CardDefinition {
    let cards = || {
        Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .for_any_player()
                .any_type(&[CardType::Artifact, CardType::Enchantment]),
        )
    };
    CardDefinition::creature(SAPRAZZAN_BAILIFF, "Saprazzan Bailiff", "{3}{U}{U}", &["Merfolk"], 2, 2)
        .with_ability(Ability::when_enters(Effect::exile(cards())).with_text("When this creature enters, exile all artifact and enchantment cards from all graveyards."))
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::ReturnToHand(cards()),
            )
            .with_text("When this creature leaves the battlefield, return all artifact and enchantment cards from all graveyards to their owners' hands."),
        )
}
