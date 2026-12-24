use crate::ids::MOAT_PIRANHAS;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::card::CardDefinition;

// Moat Piranhas: Defender (This creature can't attack.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOAT_PIRANHAS, "Moat Piranhas", "{1}{U}", &["Fish"], 3, 3)
        .with_keywords(&[Defender])
}
