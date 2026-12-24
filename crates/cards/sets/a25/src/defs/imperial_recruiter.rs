use crate::ids::IMPERIAL_RECRUITER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Imperial Recruiter: When this creature enters, search your library for a creature card with power 2 or less, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IMPERIAL_RECRUITER, "Imperial Recruiter", "{2}{R}", &["Human", "Advisor"], 1, 1).with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Creature).max_power(2), 1, CardDestination::Hand)).with_text("When this creature enters, search your library for a creature card with power 2 or less, reveal it, put it into your hand, then shuffle."))
}
