use crate::ids::HOWL_FROM_BEYOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Howl from Beyond: Target creature gets +X/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOWL_FROM_BEYOND, "Howl from Beyond", "{X}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::X,
            toughness: Amount::Fixed(0),
        },
    )
}
