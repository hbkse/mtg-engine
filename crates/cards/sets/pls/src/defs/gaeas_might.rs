use crate::helpers::*;
use crate::ids::GAEAS_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gaea's Might: Domain — Target creature gets +1/+1 until end of turn for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GAEAS_MIGHT, "Gaea's Might", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: domain(),
            toughness: domain(),
        },
    )
}
