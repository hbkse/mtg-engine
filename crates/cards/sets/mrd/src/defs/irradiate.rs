use crate::helpers::*;
use crate::ids::IRRADIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Irradiate: Target creature gets -1/-1 until end of turn for each artifact you control.
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(artifacts_you_control()), -1);
    CardDefinition::instant(IRRADIATE, "Irradiate", "{3}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: x(),
            toughness: x(),
        },
    )
}
