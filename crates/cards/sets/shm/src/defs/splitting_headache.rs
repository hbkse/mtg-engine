use crate::helpers::*;
use crate::ids::SPLITTING_HEADACHE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splitting Headache: Choose one —
// • Target player discards two cards.
// • Target player reveals their hand. You choose a card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLITTING_HEADACHE, "Splitting Headache", "{3}{B}").modal(vec![
        (
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        ),
        (
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
    ])
}
