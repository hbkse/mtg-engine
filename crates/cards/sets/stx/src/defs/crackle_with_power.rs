use crate::ids::CRACKLE_WITH_POWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Crackle with Power: Crackle with Power deals five times X damage to each of up to X targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRACKLE_WITH_POWER, "Crackle with Power", "{X}{X}{X}{R}{R}").spell(
        vec![TargetSpec::any_target().up_to_x()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Scaled(Box::new(Amount::X), 5),
        },
    )
}
