use crate::ids::RAKDOS_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rakdos Drake: Flying
// Unleash
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAKDOS_DRAKE, "Rakdos Drake", "{2}{B}", &["Drake"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .unleash()
}
