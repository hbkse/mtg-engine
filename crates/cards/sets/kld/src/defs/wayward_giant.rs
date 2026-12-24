use crate::ids::WAYWARD_GIANT;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;

// Wayward Giant: Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAYWARD_GIANT, "Wayward Giant", "{4}{R}", &["Giant"], 4, 5)
        .with_keywords(&[Menace])
}
