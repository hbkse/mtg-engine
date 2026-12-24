use crate::ids::GRIZZLY_BEARS;
use mtg_engine_core::card::CardDefinition;

// Grizzly Bears: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIZZLY_BEARS, "Grizzly Bears", "{1}{G}", &["Bear"], 2, 2)
}
