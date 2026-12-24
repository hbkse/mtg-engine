use crate::ids::CLOUDSKATE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cloudskate: Flying
// Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUDSKATE, "Cloudskate", "{1}{U}", &["Illusion"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .fading(3)
}
