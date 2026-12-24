use crate::helpers::*;
use crate::ids::ORIGIN_OF_THOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Origin of Thor: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You may discard a card. If you do, draw two cards.
// II — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control.
// III — Target creature you control deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_THOR, "Origin of Thor", "{2}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(2))),
                    otherwise: None,
                },
            )
            .with_text("I — You may discard a card. If you do, draw two cards."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::delayed_targeting(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::you_cast(ObjectFilter::spell()))),
                    vec![TargetSpec::creature().you_control()],
                    plus_one_counter(Objects::Target(0)),
                ),
            )
            .with_text("II — Whenever you cast a spell this turn, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control()],
                deals_its(
                    0,
                    DamageTo::Players(PlayerRef::EachOpponent),
                    Quantity::Power,
                ),
            )
            .with_text("III — Target creature you control deals damage equal to its power to each opponent."),
        )
}
