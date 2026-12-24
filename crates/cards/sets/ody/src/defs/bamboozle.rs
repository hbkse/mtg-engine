use crate::ids::BAMBOOZLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bamboozle: Target player reveals the top four cards of their library. You choose two of those cards and put them into that player's graveyard. Put the rest on top of their library in any order.
pub fn card() -> CardDefinition {
    let top = |n: i32| Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(Amount::Fixed(n)),
    };
    CardDefinition::sorcery(BAMBOOZLE, "Bamboozle", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(top(4)),
            Effect::call("revealed", top(4)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 4,
                },
                filter: ObjectFilter::card_in_library(),
                min: 2,
                max: 2,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_library().among(Objects::named("revealed")),
                ),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
