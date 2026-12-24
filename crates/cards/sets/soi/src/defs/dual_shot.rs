use crate::ids::DUAL_SHOT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dual Shot: Dual Shot deals 1 damage to each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DUAL_SHOT, "Dual Shot", "{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(1),
        },
    )
}
