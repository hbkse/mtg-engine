use crate::ids::PAINFUL_MEMORIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Painful Memories: Look at target opponent's hand and choose a card from it. Put that card on top of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PAINFUL_MEMORIES, "Painful Memories", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::Top,
            },
        ]),
    )
}
