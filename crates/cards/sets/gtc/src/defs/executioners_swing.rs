use crate::ids::EXECUTIONERS_SWING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Executioner's Swing: Target creature that dealt damage this turn gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXECUTIONERS_SWING, "Executioner's Swing", "{W}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().that_dealt_damage_this_turn(),
        )],
        Effect::pump(0, -5, -5),
    )
}
