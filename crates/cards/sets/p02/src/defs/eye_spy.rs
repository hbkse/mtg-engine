use crate::ids::EYE_SPY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eye Spy: Look at the top card of target player's library. You may put that card into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EYE_SPY, "Eye Spy", "{U}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryOf {
                of: PlayerRef::Target(0),
                count: 1,
            },
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
