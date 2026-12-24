use crate::ids::GUARDIAN_LIONS;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::card::CardDefinition;

// Guardian Lions: Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_LIONS, "Guardian Lions", "{4}{W}", &["Cat"], 1, 6)
        .with_keywords(&[Vigilance])
}
