use crate::ids::FURIOUS_REPRISAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Furious Reprisal: Furious Reprisal deals 2 damage to each of two targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FURIOUS_REPRISAL, "Furious Reprisal", "{3}{R}").spell(
        vec![TargetSpec::any_target().exactly(Amount::Fixed(2))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(2),
        },
    )
}
