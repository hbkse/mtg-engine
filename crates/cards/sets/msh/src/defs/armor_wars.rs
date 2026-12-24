use crate::helpers::*;
use crate::ids::ARMOR_WARS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Armor Wars: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — You may draw a card for each artifact you control. If you do, each opponent draws a card.
// II — Artifact spells you cast this turn cost {1} less to cast.
// III — This Saga deals X damage to target opponent, where X is the greatest mana value among artifacts you control.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::saga(ARMOR_WARS, "Armor Wars", "{2}{U}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: artifacts_you_control(),
                        },
                        // "If you do": only if you drew a card.
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: artifacts_you_control(),
                                n: 1,
                            },
                            Effect::DrawCards {
                                player: PlayerRef::EachOpponent,
                                count: Amount::Fixed(1),
                            },
                        ),
                    ])),
                },
            )
            .with_text("I — You may draw a card for each artifact you control. If you do, each opponent draws a card."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 611.2c: it applies to spells cast later this turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReduction {
                        spells: ObjectFilter::spell().with_type(CardType::Artifact),
                        amount: 1,
                        per: None,
                    })]),
            )
            .with_text("II — Artifact spells you cast this turn cost {1} less to cast."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Aggregate {
                        over: Objects::Matching(artifacts()),
                        what: Aggregate::GreatestManaValue,
                    },
                },
            )
            .with_text("III — This Saga deals X damage to target opponent, where X is the greatest mana value among artifacts you control."),
        )
}
