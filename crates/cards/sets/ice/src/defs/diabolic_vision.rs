use crate::helpers::*;
use crate::ids::DIABOLIC_VISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Diabolic Vision: Look at the top five cards of your library. Put one of them into your hand and the rest on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIABOLIC_VISION, "Diabolic Vision", "{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "looked at",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_library().among(Objects::named("looked at")),
                ),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
