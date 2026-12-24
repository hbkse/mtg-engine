use crate::ids::MENDING_TOUCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mending Touch: Regenerate target creature. (The next time the creature would be destroyed this turn, it isn't. Instead tap it, remove all damage from it, and remove it from combat.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENDING_TOUCH, "Mending Touch", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::regenerate(Objects::Target(0)),
    )
}
