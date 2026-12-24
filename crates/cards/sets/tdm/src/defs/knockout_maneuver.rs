use crate::helpers::*;
use crate::ids::KNOCKOUT_MANEUVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Knockout Maneuver: Put a +1/+1 counter on target creature you control, then it deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KNOCKOUT_MANEUVER, "Knockout Maneuver", "{2}{G}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(opponents_creature()),
        ],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
