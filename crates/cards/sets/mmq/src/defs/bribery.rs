use crate::ids::BRIBERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bribery: Search target opponent's library for a creature card and put that card onto the battlefield under your control. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRIBERY, "Bribery", "{3}{U}{U}").spell(
        vec![TargetSpec::opponent()],
        // Rule 701.23b: a search for a card with a stated quality may find
        // nothing. The chooser (you) controls what enters.
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
