use crate::ids::SAVAGE_SURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Savage Surge: Target creature gets +2/+2 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVAGE_SURGE, "Savage Surge", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
