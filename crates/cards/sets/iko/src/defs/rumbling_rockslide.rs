use crate::helpers::*;
use crate::ids::RUMBLING_ROCKSLIDE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rumbling Rockslide: Rumbling Rockslide deals damage to target creature equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUMBLING_ROCKSLIDE, "Rumbling Rockslide", "{3}{R}").spell(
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
