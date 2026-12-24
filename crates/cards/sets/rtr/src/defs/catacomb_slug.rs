use crate::ids::CATACOMB_SLUG;
use mtg_engine_core::card::CardDefinition;

// Catacomb Slug: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CATACOMB_SLUG, "Catacomb Slug", "{4}{B}", &["Slug"], 2, 6)
}
