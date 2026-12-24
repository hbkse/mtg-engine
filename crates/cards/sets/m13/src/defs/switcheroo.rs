use crate::ids::SWITCHEROO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Switcheroo: Exchange control of two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWITCHEROO, "Switcheroo", "{4}{U}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature()],
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
