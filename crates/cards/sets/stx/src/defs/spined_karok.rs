use crate::ids::SPINED_KAROK;
use mtg_engine_core::card::CardDefinition;

// Spined Karok:
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINED_KAROK, "Spined Karok", "{2}{G}", &["Crocodile"], 2, 4)
}
