use crate::ids::CLINGING_ANEMONES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Clinging Anemones: Evolve
// Defender
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLINGING_ANEMONES,
        "Clinging Anemones",
        "{3}{U}",
        &["Jellyfish"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::evolve())
}
