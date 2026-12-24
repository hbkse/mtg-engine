use crate::ids::ROILS_RETRIBUTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Roil's Retribution: Roil's Retribution deals 5 damage divided as you choose among any number of target attacking or blocking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROILS_RETRIBUTION, "Roil's Retribution", "{3}{W}{W}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::object(ObjectFilter::creature().in_combat()).divided(5)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
