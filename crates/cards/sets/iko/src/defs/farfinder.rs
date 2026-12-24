use crate::ids::FARFINDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Farfinder: Vigilance
// When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FARFINDER, "Farfinder", "{3}", &["Fox"], 1, 1)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::when_enters(Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::Hand)) }).with_text("When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."))
}
