use crate::ids::FARSEEK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Farseek: Search your library for a Plains, Island, Swamp, or Mountain card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FARSEEK, "Farseek", "{1}{G}").spell(
        vec![],
        Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library()
                .subtype("Plains")
                .subtype("Island")
                .subtype("Swamp")
                .subtype("Mountain"),
            max: Amount::Fixed(1),
            together: vec![],
            destination: CardDestination::BattlefieldTapped,
        },
    )
}
