use crate::ids::GATHERING_THRONG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gathering Throng: When this creature enters, you may search your library for any number of cards named Gathering Throng, reveal them, put them into your hand, then shuffle.
// A deck can have any number of cards named Gathering Throng.
// (The last line is a deck-construction rule: nothing to write.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATHERING_THRONG,
        "Gathering Throng",
        "{2}{W}",
        &["Human", "Citizen"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().named("Gathering Throng"),
                u32::MAX,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for any number of cards named Gathering Throng, reveal them, put them into your hand, then shuffle."),
    )
}
