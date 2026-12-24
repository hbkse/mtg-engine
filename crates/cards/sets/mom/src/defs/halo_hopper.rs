use crate::ids::HALO_HOPPER;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType};

// Halo Hopper: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALO_HOPPER, "Halo Hopper", "{3}", &["Frog"], 3, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Convoke])
}
