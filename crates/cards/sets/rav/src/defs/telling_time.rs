use crate::ids::TELLING_TIME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Telling Time: Look at the top three cards of your library. Put one of those cards into your hand, one on top of your library, and one on the bottom of your library.
pub fn card() -> CardDefinition {
    let pick = |count, destination, rest| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(count),
        filter: ObjectFilter::in_zone(FilterZone::Any),
        min: 1,
        max: 1,
        destination,
        rest,
        together: vec![],
    };
    CardDefinition::instant(TELLING_TIME, "Telling Time", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            // One of the three into your hand; the other two stay on top.
            pick(3, CardDestination::Hand, RestDestination::Stay),
            // One of those two stays on top, the last one goes to the
            // bottom.
            pick(
                2,
                CardDestination::TopOfLibrary,
                RestDestination::BottomOfLibraryAnyOrder,
            ),
        ]),
    )
}
