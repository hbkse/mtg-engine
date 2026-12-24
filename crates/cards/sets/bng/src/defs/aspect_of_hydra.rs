use crate::ids::ASPECT_OF_HYDRA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Aspect of Hydra: Target creature gets +X/+X until end of turn, where X is your devotion to green. (Each {G} in the mana costs of permanents you control counts toward your devotion to green.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASPECT_OF_HYDRA, "Aspect of Hydra", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Devotion(vec![Color::Green]),
            toughness: Amount::Devotion(vec![Color::Green]),
        },
    )
}
