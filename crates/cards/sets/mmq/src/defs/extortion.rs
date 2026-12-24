use crate::ids::EXTORTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Extortion: Look at target player's hand and choose up to two cards from it. That player discards those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTORTION, "Extortion", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        // Rules 608.2d, 701.9a: up to two, discarded together.
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand(),
            min: 0,
            max: 2,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
