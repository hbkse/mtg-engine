use crate::helpers::*;
use crate::ids::THAWING_GLACIERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Thawing Glaciers: This land enters tapped.
// {1}, {T}: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Return this land to its owner's hand at the beginning of the next cleanup step.
pub fn card() -> CardDefinition {
    CardDefinition::land(THAWING_GLACIERS,"Thawing Glaciers")
.with_ability(Ability::enters_tapped())
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::seq(vec![Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::BattlefieldTapped), Effect::delayed(DelayedAt::NextCleanup, Effect::ReturnToHand(Objects::This))])).with_text("{1}, {T}: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Return this land to its owner's hand at the beginning of the next cleanup step."))
}
