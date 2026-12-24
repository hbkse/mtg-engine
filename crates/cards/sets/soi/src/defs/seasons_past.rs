use crate::ids::SEASONS_PAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Seasons Past: Return any number of cards with different mana values from your graveyard to your hand. Put Seasons Past on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASONS_PAST, "Seasons Past", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::GraveyardOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_graveyard().you_own(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![Together::DifferentManaValues],
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
