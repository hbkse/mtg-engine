use crate::helpers::*;
use crate::ids::HUNTERS_MARK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunter's Mark: This spell costs {3} less to cast if it targets a blue permanent you don't control.
// This spell can't be countered.
// Target creature you control gets +1/+1 until end of turn. Then it deals damage equal to its power to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HUNTERS_MARK, "Hunter's Mark", "{3}{G}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::Matches {
                what: Objects::Target(1),
                filter: ObjectFilter::permanent()
                    .color(Color::Blue)
                    .opponent_controls(),
            }),
        })
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(creature_or_planeswalker().opponent_controls()),
            ],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                deals_its(0, 1, Quantity::Power),
            ]),
        )
}
