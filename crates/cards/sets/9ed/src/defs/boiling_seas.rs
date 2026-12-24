use crate::ids::BOILING_SEAS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Boiling Seas: Destroy all Islands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOILING_SEAS, "Boiling Seas", "{3}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Island"),
        )),
    )
}
