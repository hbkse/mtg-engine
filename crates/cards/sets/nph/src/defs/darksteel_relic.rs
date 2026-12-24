use crate::ids::DARKSTEEL_RELIC;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Darksteel Relic: Indestructible (Effects that say "destroy" don't destroy this artifact.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_RELIC, "Darksteel Relic", "{0}")
        .with_keywords(&[Keyword::Indestructible])
}
