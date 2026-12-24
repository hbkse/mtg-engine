use crate::helpers::*;
use crate::ids::TRUCK_TOSS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Truck Toss: This spell costs {2} less to cast if you control a Vehicle.
// Truck Toss deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUCK_TOSS, "Truck Toss", "{2}{R}{R}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().subtype("Vehicle"),
                1,
            )),
        })
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
