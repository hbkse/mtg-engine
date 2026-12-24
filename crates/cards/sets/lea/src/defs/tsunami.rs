use crate::ids::TSUNAMI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tsunami: Destroy all Islands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TSUNAMI, "Tsunami", "{3}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Island"),
        )),
    )
}
