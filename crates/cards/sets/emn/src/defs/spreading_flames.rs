use crate::ids::SPREADING_FLAMES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spreading Flames: Spreading Flames deals 6 damage divided as you choose among any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPREADING_FLAMES, "Spreading Flames", "{6}{R}").spell(
        vec![TargetSpec::creature().divided(6)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
