use crate::ids::BOULDERFALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Boulderfall: Boulderfall deals 5 damage divided as you choose among any number of targets.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOULDERFALL, "Boulderfall", "{6}{R}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::any_target().divided(5)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
