use crate::helpers::*;
use crate::ids::NIGHTSNARE;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nightsnare: Target opponent reveals their hand. You may choose a nonland card from it. If you do, that player discards that card. If you don't, that player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTSNARE, "Nightsnare", "{3}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            // Rule 701.9a: a card chosen from a hand into the graveyard is
            // discarded.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(Land),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                })),
                discard_for(2, PlayerRef::Target(0)),
            ),
        ]),
    )
}
