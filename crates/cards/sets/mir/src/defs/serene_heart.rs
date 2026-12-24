use crate::ids::SERENE_HEART;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Serene Heart: Destroy all Auras.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SERENE_HEART, "Serene Heart", "{1}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent().subtype("Aura"))),
    )
}
