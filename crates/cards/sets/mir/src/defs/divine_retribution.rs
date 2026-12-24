use crate::helpers::*;
use crate::ids::DIVINE_RETRIBUTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Divine Retribution: Divine Retribution deals damage to target attacking creature equal to the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIVINE_RETRIBUTION, "Divine Retribution", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: count(ObjectFilter::creature().attacking()),
        },
    )
}
