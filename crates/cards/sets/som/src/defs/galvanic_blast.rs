use crate::helpers::*;
use crate::ids::GALVANIC_BLAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Galvanic Blast: Galvanic Blast deals 2 damage to any target.
// Metalcraft — Galvanic Blast deals 4 damage instead if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALVANIC_BLAST, "Galvanic Blast", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::if_else(metalcraft(), Effect::damage(4, 0), Effect::damage(2, 0)),
    )
}
