use crate::helpers::*;
use crate::ids::CHARGE_THE_SANCTUM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Charge the Sanctum: Choose one — • Creatures you control get +2/+0 until end of turn. • Target creature gets +2/+0 and gains first strike until end of turn. Put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHARGE_THE_SANCTUM, "Charge the Sanctum", "{2}{R/W}").modal(vec![
        (vec![], pump_team(2, 0)),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), FirstStrike),
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            ]),
        ),
    ])
}
