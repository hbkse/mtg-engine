use crate::helpers::*;
use crate::ids::ANIMISTS_MIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Animist's Might: This spell costs {2} less to cast if it targets a legendary creature you control.
// Target creature you control deals damage equal to twice its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANIMISTS_MIGHT, "Animist's Might", "{2}{G}")
        // Rule 601.2f: judged with the chosen targets.
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(0),
                filter: creatures_you_control().supertype(Supertype::Legendary),
            }),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(creature_or_planeswalker().opponent_controls()),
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
