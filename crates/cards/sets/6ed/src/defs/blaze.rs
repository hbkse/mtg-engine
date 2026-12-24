use crate::ids::BLAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Blaze: Blaze deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLAZE, "Blaze", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::X,
        },
    )
}
