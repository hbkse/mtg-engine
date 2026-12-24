use crate::ids::INAME_DEATH_ASPECT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Iname, Death Aspect: When Iname enters, you may search your library for any number of Spirit cards, put them into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INAME_DEATH_ASPECT, "Iname, Death Aspect", "{4}{B}{B}", &["Spirit"], 4, 4)
.legendary()
.with_ability(Ability::when_enters(Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Spirit"), u32::MAX, CardDestination::Graveyard)) }).with_text("When Iname enters, you may search your library for any number of Spirit cards, put them into your graveyard, then shuffle."))
}
