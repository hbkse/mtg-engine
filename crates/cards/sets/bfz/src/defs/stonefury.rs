use crate::helpers::*;
use crate::ids::STONEFURY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stonefury: Stonefury deals damage to target creature equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STONEFURY, "Stonefury", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
        },
    )
}
