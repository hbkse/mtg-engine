use crate::helpers::*;
use crate::ids::CENTAUR_ROOTCASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Centaur Rootcaster: Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CENTAUR_ROOTCASTER, "Centaur Rootcaster", "{3}{G}", &["Centaur", "Druid"], 2, 2)
    .with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], may(search_basic_lands(1, CardDestination::BattlefieldTapped))).with_text("Whenever this creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."))
}
