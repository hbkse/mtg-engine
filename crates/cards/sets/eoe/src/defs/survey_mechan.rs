use crate::helpers::*;
use crate::ids::SURVEY_MECHAN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Survey Mechan: Flying
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// {10}, Sacrifice this creature: It deals 3 damage to any target. Target player draws three cards and gains 3 life. This ability costs {X} less to activate, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVEY_MECHAN,
        "Survey Mechan",
        "{4}",
        &["Robot"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Hexproof])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            }),
            ..ActivatedAbility::new(
                vec![mana("{10}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target(), TargetSpec::player().separate_word()],
                Effect::seq(vec![
                    Effect::damage(3, 0),
                    Effect::DrawCards {
                        player: PlayerRef::Target(1),
                        count: Amount::Fixed(3),
                    },
                    Effect::GainLife {
                        player: PlayerRef::Target(1),
                        amount: Amount::Fixed(3),
                    },
                ]),
            )
        })
        .with_text("{10}, Sacrifice this creature: It deals 3 damage to any target. Target player draws three cards and gains 3 life. This ability costs {X} less to activate, where X is the number of differently named lands you control."),
    )
}
