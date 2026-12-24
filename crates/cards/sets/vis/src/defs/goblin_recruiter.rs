use crate::ids::GOBLIN_RECRUITER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Goblin Recruiter: When this creature enters, search your library for any number of Goblin cards, reveal them, then shuffle and put those cards on top in any order.
// Rules 701.23a / 401.4: the found cards stay put through the search and
// the shuffle, then go on top in the searcher's order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_RECRUITER,
        "Goblin Recruiter",
        "{1}{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library().subtype("Goblin"), u32::MAX, CardDestination::Stay).named("found"),
            Effect::PutIntoLibrary {
                what: Objects::named("found"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]))
        .with_text("When this creature enters, search your library for any number of Goblin cards, reveal them, then shuffle and put those cards on top in any order."),
    )
}
