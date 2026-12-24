use crate::ids::ENRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enrage: Target creature gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENRAGE, "Enrage", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::X,
            toughness: Amount::Fixed(0),
        },
    )
}
