use crate::ids::TRAINED_CARACAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Trained Caracal: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAINED_CARACAL, "Trained Caracal", "{W}", &["Cat"], 1, 1)
        .with_keywords(&[Keyword::Lifelink])
}
