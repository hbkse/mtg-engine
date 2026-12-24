use crate::ids::MITOTIC_MANIPULATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mitotic Manipulation: Look at the top seven cards of your library. You may put one of those cards onto the battlefield if it has the same name as a permanent. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MITOTIC_MANIPULATION, "Mitotic Manipulation", "{1}{U}{U}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(7),
            filter: ObjectFilter::card_in_library()
                .shares(SharedQuality::Name, ObjectFilter::permanent()),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryAnyOrder,
            together: vec![],
        },
    )
}
