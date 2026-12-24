use crate::helpers::*;
use crate::ids::THUNDERHERD_MIGRATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::target::ObjectFilter;

// Thunderherd Migration: As an additional cost to cast this spell, reveal a Dinosaur card from your hand or pay {1}.
// Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THUNDERHERD_MIGRATION, "Thunderherd Migration", "{1}{G}")
        .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
            Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Dinosaur")),
            mana("{1}"),
        ])))
        .spell(
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
}
