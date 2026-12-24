use crate::ids::BATTALION_FOOT_SOLDIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Battalion Foot Soldier: When this creature enters, you may search your library for any number of cards named Battalion Foot Soldier, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTALION_FOOT_SOLDIER,
        "Battalion Foot Soldier",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        // Rule 701.23a: a search, then the shuffle.
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().named("Battalion Foot Soldier"), u32::MAX, CardDestination::Hand)),
        })
        .with_text("When this creature enters, you may search your library for any number of cards named Battalion Foot Soldier, reveal them, put them into your hand, then shuffle."),
    )
}
