use crate::ids::YOTIAN_SOLDIER;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Yotian Soldier: Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(YOTIAN_SOLDIER, "Yotian Soldier", "{3}", &["Soldier"], 1, 4)
        .also_type(Artifact)
        .with_keywords(&[Vigilance])
}
