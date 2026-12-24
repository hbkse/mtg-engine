use crate::ids::FLASHFIRES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flashfires: Destroy all Plains.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLASHFIRES, "Flashfires", "{3}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Plains"),
        )),
    )
}
