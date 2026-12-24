use crate::ids::AGONIZING_MEMORIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agonizing Memories: Look at target player's hand and choose two cards from it. Put them on top of that player's library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGONIZING_MEMORIES, "Agonizing Memories", "{2}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 2,
                max: 2,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
