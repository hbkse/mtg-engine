use crate::ids::ANDROMEDAN_AUTOMATONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Andromedan Automatons: When this creature enters, you may search your library for any number of cards named Andromedan Automatons, reveal them, put them into your hand, then shuffle.
// A deck can have any number of cards named Andromedan Automatons.
// (The last line is a deck-construction rule: nothing to write.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANDROMEDAN_AUTOMATONS,
        "Andromedan Automatons",
        "{2}{W}",
        &["Android"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().named("Andromedan Automatons"),
                u32::MAX,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for any number of cards named Andromedan Automatons, reveal them, put them into your hand, then shuffle."),
    )
}
