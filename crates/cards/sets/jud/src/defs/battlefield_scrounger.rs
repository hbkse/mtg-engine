use crate::helpers::*;
use crate::ids::BATTLEFIELD_SCROUNGER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Battlefield Scrounger: Threshold — Put three cards from your graveyard on the bottom of your library: This creature gets +3/+3 until end of turn. Activate only once each turn and only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLEFIELD_SCROUNGER, "Battlefield Scrounger", "{3}{G}{G}", &["Centaur"], 3, 3)
    .with_ability(threshold_activated(vec![Cost::put_on_bottom_of_library(ObjectFilter::card_in_graveyard().you_own(), 3)], vec![], Effect::pump_self(3, 3)).activate_only_once_each_turn().with_text("Threshold — Put three cards from your graveyard on the bottom of your library: This creature gets +3/+3 until end of turn. Activate only once each turn and only if there are seven or more cards in your graveyard."))
}
