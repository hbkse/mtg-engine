use crate::ids::OSTRACIZE;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ostracize: Target opponent reveals their hand. You choose a creature card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OSTRACIZE, "Ostracize", "{B}").spell(
        vec![TargetSpec::opponent()],
        // Rule 701.9a: a card chosen from a hand into the graveyard is
        // discarded.
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().with_type(Creature),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
