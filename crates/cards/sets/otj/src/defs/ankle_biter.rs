use crate::ids::ANKLE_BITER;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;

// Ankle Biter: Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANKLE_BITER, "Ankle Biter", "{G}", &["Snake"], 1, 1)
        .with_keywords(&[Deathtouch])
}
