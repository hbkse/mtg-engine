use crate::helpers::*;
use crate::ids::ARCHANGELS_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Archangel's Light: You gain 2 life for each card in your graveyard, then shuffle your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARCHANGELS_LIGHT, "Archangel's Light", "{7}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
                    2,
                ),
            },
            Effect::PutIntoLibrary {
                what: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
