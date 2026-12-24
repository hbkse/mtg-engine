use crate::ids::SEDGE_SCORPION;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Sedge Scorpion: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEDGE_SCORPION, "Sedge Scorpion", "{G}", &["Scorpion"], 1, 1)
        .with_keywords(&[Deathtouch])
}
