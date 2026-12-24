use crate::helpers::*;
use crate::ids::DRAG_DOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Drag Down: Domain — Target creature gets -1/-1 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    let minus = || Amount::Scaled(Box::new(domain()), -1);
    CardDefinition::instant(DRAG_DOWN, "Drag Down", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: minus(),
            toughness: minus(),
        },
    )
}
