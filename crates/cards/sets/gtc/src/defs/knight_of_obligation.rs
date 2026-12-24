use crate::ids::KNIGHT_OF_OBLIGATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Knight of Obligation: Vigilance
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_OBLIGATION,
        "Knight of Obligation",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::extort())
}
