use crate::ids::EXTRACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extract: Search target player's library for a card and exile it. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTRACT, "Extract", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
