use crate::helpers::*;
use crate::ids::TERRIFIC_TEAM_UP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Terrific Team-Up: This spell costs {2} less to cast if you control a permanent with mana value 4 or greater.
// One or two target creatures you control each get +1/+0 until end of turn. They each deal damage equal to their power to target creature an opponent controls.
// (The second creature is an optional target; an unchosen one is skipped.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TERRIFIC_TEAM_UP, "Terrific Team-Up", "{3}{G}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().min_mana_value(4),
                1,
            )),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().you_control().optional(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::pump(1, 1, 0),
                deals_its(0, 2, Quantity::Power).and_deals(
                    Objects::Target(1),
                    DamageTo::Target(2),
                    Amount::Quantity {
                        of: Objects::Target(1),
                        what: Quantity::Power,
                    },
                ),
            ]),
        )
}
