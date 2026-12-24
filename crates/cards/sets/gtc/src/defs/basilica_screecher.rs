use crate::ids::BASILICA_SCREECHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Basilica Screecher: Flying
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASILICA_SCREECHER,
        "Basilica Screecher",
        "{1}{B}",
        &["Bat"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::extort())
}
