use crate::helpers::*;
use crate::ids::STORM_OF_STEEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Storm of Steel: Storm of Steel deals 2 damage to each of one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_OF_STEEL, "Storm of Steel", "{3}{R}").spell(
        vec![
            TargetSpec::any_target(),
            TargetSpec::any_target().optional(),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(2),
        },
    )
}
