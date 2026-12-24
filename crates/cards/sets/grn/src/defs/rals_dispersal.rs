use crate::ids::RALS_DISPERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ral's Dispersal: Return target creature to its owner's hand. You may search your library and/or graveyard for a card named Ral, Caller of Storms, reveal it, and put it into your hand. If you search your library this way, shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALS_DISPERSAL, "Ral's Dispersal", "{3}{U}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::Optional {
                // Rules 608.2d, 701.23a: the library, the graveyard or both;
                // only a library searched is shuffled.
                effect: Box::new(Effect::search_and_or(
                    vec![CardSource::Library, CardSource::Graveyard],
                    |from| Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from,
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .named("Ral, Caller of Storms"),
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
