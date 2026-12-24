use crate::ids::MAGMA_HELLION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Magma Hellion: Assist (Another player can pay up to {6} of this spell's cost.)
// Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGMA_HELLION, "Magma Hellion", "{6}{R}", &["Hellion"], 5, 4)
        .with_ability(Ability::assist())
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
}
