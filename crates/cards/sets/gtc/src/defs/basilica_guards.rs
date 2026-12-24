use crate::ids::BASILICA_GUARDS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Basilica Guards: Defender
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASILICA_GUARDS,
        "Basilica Guards",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::extort())
}
