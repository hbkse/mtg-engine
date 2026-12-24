use crate::ids::WILL_FORGED_GOLEM;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Will-Forged Golem: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILL_FORGED_GOLEM,
        "Will-Forged Golem",
        "{6}",
        &["Golem"],
        4,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Convoke])
}
