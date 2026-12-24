use crate::ids::SYPHON_FUEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Syphon Fuel: Target creature gets -6/-6 until end of turn. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYPHON_FUEL, "Syphon Fuel", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -6, -6), Effect::gain_life(2)]),
    )
}
