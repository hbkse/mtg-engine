use crate::helpers::*;
use crate::ids::ARTILLERY_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artillery Blast: Domain — Artillery Blast deals X damage to target tapped creature, where X is 1 plus the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTILLERY_BLAST, "Artillery Blast", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Plus(Box::new(domain()), 1),
        },
    )
}
