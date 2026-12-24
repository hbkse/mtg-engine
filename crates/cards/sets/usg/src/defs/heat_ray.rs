use crate::ids::HEAT_RAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heat Ray: Heat Ray deals X damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEAT_RAY, "Heat Ray", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::X,
        },
    )
}
