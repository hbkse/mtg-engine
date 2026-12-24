use crate::ids::DAMNATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Damnation: Destroy all creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAMNATION, "Damnation", "{2}{B}{B}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
    )
}
