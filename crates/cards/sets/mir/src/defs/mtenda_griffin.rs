use crate::helpers::*;
use crate::ids::MTENDA_GRIFFIN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Mtenda Griffin: Flying
// {W}, {T}: Return this creature to its owner's hand and return target Griffin card from your graveyard to your hand. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MTENDA_GRIFFIN,
        "Mtenda Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![mana("{W}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Griffin"),
                )],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::This),
                    Effect::ReturnToHand(Objects::Target(0)),
                ]),
            )
        })
        .with_text("{W}, {T}: Return this creature to its owner's hand and return target Griffin card from your graveyard to your hand. Activate only during your upkeep."),
    )
}
