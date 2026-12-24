use crate::ids::DOVINS_DISMISSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dovin's Dismissal: Put up to one target tapped creature on top of its owner's library. You may search your library and/or graveyard for a card named Dovin, Architect of Law, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOVINS_DISMISSAL, "Dovin's Dismissal", "{2}{W}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true)).optional()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::Optional {
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Dovin, Architect of Law"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::ShuffleLibrary,
                        together: vec![],
                    },
                )),
            },
        ]),
    )
}
