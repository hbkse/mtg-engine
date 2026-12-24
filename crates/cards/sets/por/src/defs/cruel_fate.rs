use crate::ids::CRUEL_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cruel Fate: Look at the top five cards of target opponent's library. Put one of those cards into that player's graveyard and the rest on top of their library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUEL_FATE, "Cruel Fate", "{4}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::call(
                "looked at",
                Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 5,
                },
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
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
