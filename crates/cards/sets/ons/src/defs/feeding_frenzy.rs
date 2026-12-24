use crate::helpers::*;
use crate::ids::FEEDING_FRENZY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Feeding Frenzy: Target creature gets -X/-X until end of turn, where X is the number of Zombies on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEEDING_FRENZY, "Feeding Frenzy", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        pump_by(0, minus_x(), minus_x()),
    )
}

/// -X, where X is the number of Zombies on the battlefield.
fn minus_x() -> Amount {
    Amount::Scaled(Box::new(number_of("Zombie")), -1)
}
