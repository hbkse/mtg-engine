use crate::helpers::*;
use crate::ids::SCREAMS_OF_THE_DAMNED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Screams of the Damned: {1}{B}, Exile a card from your graveyard: This enchantment deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SCREAMS_OF_THE_DAMNED, "Screams of the Damned", "{3}{B}{B}")
    .with_ability(Ability::activated(vec![mana("{1}{B}"), Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own(), 1)], vec![], damage_each_creature_and_player(ObjectFilter::creature(), 1)).with_text("{1}{B}, Exile a card from your graveyard: This enchantment deals 1 damage to each creature and each player."))
}
