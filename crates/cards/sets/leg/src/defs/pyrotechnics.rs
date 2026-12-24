use crate::ids::PYROTECHNICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pyrotechnics: Pyrotechnics deals 4 damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PYROTECHNICS, "Pyrotechnics", "{4}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided(4)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
