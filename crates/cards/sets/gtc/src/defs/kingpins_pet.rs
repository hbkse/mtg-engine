use crate::ids::KINGPINS_PET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Kingpin's Pet: Flying
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINGPINS_PET,
        "Kingpin's Pet",
        "{1}{W}{B}",
        &["Thrull"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::extort())
}
