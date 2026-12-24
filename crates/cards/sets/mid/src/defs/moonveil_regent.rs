use crate::ids::MOONVEIL_REGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moonveil Regent: Flying
// Whenever you cast a spell, you may discard your hand. If you do, draw a card for each of that spell's colors.
// When this creature dies, it deals X damage to any target, where X is the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONVEIL_REGENT,
        "Moonveil Regent",
        "{3}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ColorCount,
                        },
                    },
                ])),
            },
        )
        .with_text("Whenever you cast a spell, you may discard your hand. If you do, draw a card for each of that spell's colors."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().you_control()),
                    what: Aggregate::DistinctColors,
                },
            },
        )
        .with_text("When this creature dies, it deals X damage to any target, where X is the number of colors among permanents you control."),
    )
}
