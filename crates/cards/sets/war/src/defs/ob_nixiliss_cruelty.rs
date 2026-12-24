use crate::helpers::*;
use crate::ids::OB_NIXILISS_CRUELTY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ob Nixilis's Cruelty: Target creature gets -5/-5 until end of turn. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OB_NIXILISS_CRUELTY, "Ob Nixilis's Cruelty", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::pump(0, -5, -5)]),
    )
}
