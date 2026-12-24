use crate::ids::CARAVAN_HURDA;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Caravan Hurda: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARAVAN_HURDA, "Caravan Hurda", "{4}{W}", &["Giant"], 1, 5)
        .with_keywords(&[Keyword::Lifelink])
}
