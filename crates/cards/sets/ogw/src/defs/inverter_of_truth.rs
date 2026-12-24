use crate::ids::INVERTER_OF_TRUTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Inverter of Truth: Devoid (This card has no color.)
// Flying
// When this creature enters, exile all cards from your library face down, then shuffle all cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INVERTER_OF_TRUTH, "Inverter of Truth", "{2}{B}{B}", &["Eldrazi"], 6, 6)
        .devoid()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ExileFaceDown(Objects::Matching(ObjectFilter::card_in_library().you_own())),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                    position: LibraryPosition::Shuffled,
                },
            ]))
            .with_text("When this creature enters, exile all cards from your library face down, then shuffle all cards from your graveyard into your library."),
        )
}
