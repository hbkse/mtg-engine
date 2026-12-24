use crate::ids::FUEL_FOR_THE_CAUSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fuel for the Cause: Counter target spell, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FUEL_FOR_THE_CAUSE, "Fuel for the Cause", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::Proliferate]),
    )
}
