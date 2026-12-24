use crate::helpers::*;
use crate::ids::MIRRAN_METTLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirran Mettle: Target creature gets +2/+2 until end of turn.
// Metalcraft — That creature gets +4/+4 until end of turn instead if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRRAN_METTLE, "Mirran Mettle", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(metalcraft(), Effect::pump(0, 4, 4), Effect::pump(0, 2, 2)),
    )
}
