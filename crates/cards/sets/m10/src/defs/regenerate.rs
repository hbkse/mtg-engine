use crate::ids::REGENERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Regenerate: Regenerate target creature. (The next time that creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(REGENERATE, "Regenerate", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::regenerate(Objects::Target(0)),
    )
}
