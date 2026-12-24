use crate::ids::POISON_THE_WATERS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Poison the Waters: Choose one —
// • All creatures get -1/-1 until end of turn.
// • Target player reveals their hand. You choose an artifact or creature card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POISON_THE_WATERS, "Poison the Waters", "{1}{B}").modal(vec![
        (
            vec![],
            // Rule 611.2c: the creatures on the battlefield as it resolves.
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
        (
            vec![TargetSpec::player()],
            // Rule 701.9a: a card chosen from a hand into the graveyard is
            // discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .any_type(&[CardType::Artifact, CardType::Creature]),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
    ])
}
