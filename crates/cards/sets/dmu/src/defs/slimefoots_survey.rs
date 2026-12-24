use crate::helpers::*;
use crate::ids::SLIMEFOOTS_SURVEY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Slimefoot's Survey: Domain — Search your library for up to two land cards that each have a basic land type, put them onto the battlefield tapped, then shuffle. Look at the top X cards of your library, where X is the number of basic land types among lands you control. Put up to one of them on top of your library and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // Rule 205.3i: the basic land types are Plains, Island, Swamp, Mountain
    // and Forest; a land card "has" one if it has at least one of them.
    let basic_typed_land = ObjectFilter::card_in_library()
        .with_type(CardType::Land)
        .subtype("Plains")
        .subtype("Island")
        .subtype("Swamp")
        .subtype("Mountain")
        .subtype("Forest");
    CardDefinition::sorcery(SLIMEFOOTS_SURVEY, "Slimefoot's Survey", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(basic_typed_land, 2, CardDestination::BattlefieldTapped),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(domain()),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]),
    )
}
