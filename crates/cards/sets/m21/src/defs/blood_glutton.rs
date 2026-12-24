use crate::ids::BLOOD_GLUTTON;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

// Blood Glutton: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_GLUTTON, "Blood Glutton", "{4}{B}", &["Vampire"], 4, 3)
        .with_keywords(&[Lifelink])
}
