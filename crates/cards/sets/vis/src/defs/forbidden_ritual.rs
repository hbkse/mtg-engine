use crate::helpers::*;
use crate::ids::FORBIDDEN_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forbidden Ritual: Sacrifice a nontoken permanent. If you do, target opponent loses 2 life unless that player sacrifices a permanent of their choice or discards a card. You may repeat this process any number of times.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORBIDDEN_RITUAL, "Forbidden Ritual", "{2}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::may_repeat(Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().token(false),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("sacrificed"),
                    n: 1,
                },
                Effect::PayOrElse {
                    payer: PlayerRef::Target(0),
                    cost: ResolutionCost::SacrificeOrDiscard {
                        sacrifice: ObjectFilter::permanent(),
                        discard: ObjectFilter::card_in_hand(),
                    },
                    then: None,
                    otherwise: Some(Box::new(lose(2, PlayerRef::Target(0)))),
                },
            ),
        ])),
    )
}
