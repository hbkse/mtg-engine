use crate::helpers::*;
use crate::ids::SQUASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Squash: This spell costs {3} less to cast if you control a Giant.
// Squash deals 6 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SQUASH, "Squash", "{4}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(you_control_one(ObjectFilter::permanent().subtype("Giant"))),
        })
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(6),
            },
        )
}
