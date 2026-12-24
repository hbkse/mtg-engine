use crate::ids::JAGGED_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jagged Lightning: Jagged Lightning deals 3 damage to each of two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JAGGED_LIGHTNING, "Jagged Lightning", "{3}{R}{R}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Fixed(3),
        },
    )
}
