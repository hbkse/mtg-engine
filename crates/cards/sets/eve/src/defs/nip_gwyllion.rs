use crate::ids::NIP_GWYLLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nip Gwyllion: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIP_GWYLLION, "Nip Gwyllion", "{W/B}", &["Hag"], 1, 1)
        .with_keywords(&[Keyword::Lifelink])
}
