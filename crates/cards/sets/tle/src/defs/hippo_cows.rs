use crate::helpers::*;
use crate::ids::HIPPO_COWS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hippo-Cows: Trample (This creature can deal excess combat damage to the player it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIPPO_COWS, "Hippo-Cows", "{4}{G}", &["Hippo", "Ox"], 5, 4)
        .with_keywords(&[Keyword::Trample])
}
