use crate::ids::DAGGERDROME_IMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Daggerdrome Imp: Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAGGERDROME_IMP, "Daggerdrome Imp", "{1}{B}", &["Imp"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
}
