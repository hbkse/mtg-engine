use crate::helpers::*;
use crate::ids::MAGMA_SPRAY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magma Spray: Magma Spray deals 2 damage to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGMA_SPRAY, "Magma Spray", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(2, 0)]),
    )
}
