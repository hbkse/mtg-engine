use crate::ids::DENYING_WIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Denying Wind: Search target player's library for up to seven cards and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DENYING_WIND, "Denying Wind", "{7}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: 7,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
