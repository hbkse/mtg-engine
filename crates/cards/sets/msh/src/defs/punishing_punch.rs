use crate::helpers::*;
use crate::ids::PUNISHING_PUNCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Punishing Punch: This spell costs {2} less to cast if there are two or more creature cards in your graveyard.
// Target creature you control deals damage equal to twice its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUNISHING_PUNCH, "Punishing Punch", "{2}{G}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: count(creature_card_in_your_graveyard()),
                n: 2,
            }),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Scaled(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    }),
                    2,
                ),
            },
        )
}
