use crate::ids::DWARVEN_RECRUITER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dwarven Recruiter: When this creature enters, search your library for any number of Dwarf cards, reveal them, then shuffle and put those cards on top in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_RECRUITER, "Dwarven Recruiter", "{2}{R}", &["Dwarf"], 2, 2)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
  Effect::search_library(ObjectFilter::card_in_library().subtype("Dwarf"), u32::MAX, CardDestination::Stay).named("found"),
  Effect::PutIntoLibrary { what: Objects::named("found"), position: LibraryPosition::TopInAnyOrder },
  ])).with_text("When this creature enters, search your library for any number of Dwarf cards, reveal them, then shuffle and put those cards on top in any order."))
}
