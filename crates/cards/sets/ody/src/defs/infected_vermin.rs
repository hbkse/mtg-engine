use crate::helpers::*;
use crate::ids::INFECTED_VERMIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Infected Vermin: {2}{B}: This creature deals 1 damage to each creature and each player.
// Threshold — {3}{B}: This creature deals 3 damage to each creature and each player. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFECTED_VERMIN, "Infected Vermin", "{2}{B}", &["Rat"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{2}{B}")], vec![], damage_each_creature_and_player(ObjectFilter::creature(), 1)).with_text("{2}{B}: This creature deals 1 damage to each creature and each player."))
    .with_ability(threshold_activated(vec![mana("{3}{B}")], vec![], damage_each_creature_and_player(ObjectFilter::creature(), 3)).with_text("Threshold — {3}{B}: This creature deals 3 damage to each creature and each player. Activate only if there are seven or more cards in your graveyard."))
}
