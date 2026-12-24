use crate::ids::DEATH_WIND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Death Wind: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_WIND, "Death Wind", "{X}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Scaled(Box::new(Amount::X), -1),
            toughness: Amount::Scaled(Box::new(Amount::X), -1),
        },
    )
}
