use crate::helpers::*;
use crate::ids::ACCELERATED_MUTATION;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Accelerated Mutation: Target creature gets +X/+X until end of turn, where X is the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACCELERATED_MUTATION, "Accelerated Mutation", "{3}{G}{G}").spell(
        vec![TargetSpec::creature()],
        pump_by(0, greatest_mana_value(), greatest_mana_value()),
    )
}
