use crate::helpers::*;
use crate::ids::STEELSHAPER_APPRENTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Steelshaper Apprentice: {W}, {T}, Return this creature to its owner's hand: Search your library for an Equipment card, reveal that card, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEELSHAPER_APPRENTICE, "Steelshaper Apprentice", "{2}{W}{W}", &["Human", "Soldier"], 1, 3)
.with_ability(Ability::activated(vec![mana("{W}"), Cost::Tap, Cost::ReturnThisToHand], vec![], Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment"), 1, CardDestination::Hand)).with_text("{W}, {T}, Return this creature to its owner's hand: Search your library for an Equipment card, reveal that card, put it into your hand, then shuffle."))
}
