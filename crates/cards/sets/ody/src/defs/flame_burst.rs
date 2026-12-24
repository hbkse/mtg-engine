use crate::helpers::*;
use crate::ids::FLAME_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flame Burst: Flame Burst deals X damage to any target, where X is 2 plus the number of cards named Flame Burst in all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_BURST, "Flame Burst", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(Box::new(named_in_graveyards("Flame Burst")), 2),
        },
    )
}
