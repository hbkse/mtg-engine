use crate::ids::SKY_TERROR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sky Terror: Flying, menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKY_TERROR, "Sky Terror", "{R}{W}", &["Dinosaur"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Menace])
}
