use crate::ids::ORNITHOPTER;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Ornithopter: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORNITHOPTER, "Ornithopter", "{0}", &["Thopter"], 0, 2)
        .also_type(Artifact)
        .with_keywords(&[Flying])
}
