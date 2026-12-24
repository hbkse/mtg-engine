use crate::ids::PINNACLE_OF_RAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pinnacle of Rage: Pinnacle of Rage deals 3 damage to each of two targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PINNACLE_OF_RAGE, "Pinnacle of Rage", "{4}{R}{R}").spell(
        vec![TargetSpec::any_target().exactly(Amount::Fixed(2))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(3),
        },
    )
}
