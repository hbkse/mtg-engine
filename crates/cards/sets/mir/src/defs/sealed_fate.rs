use crate::ids::SEALED_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sealed Fate: Look at the top X cards of target opponent's library. Exile one of those cards and put the rest back on top of that player's library in any order.
pub fn card() -> CardDefinition {
    let top = |n: Amount| Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(n),
    };
    CardDefinition::sorcery(SEALED_FATE, "Sealed Fate", "{X}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Matching(ObjectFilter::card_in_library().among(top(Amount::X))),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::PutIntoLibrary {
                what: top(Amount::Plus(Box::new(Amount::X), -1)),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
