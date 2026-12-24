use crate::ids::SYNDIC_OF_TITHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Syndic of Tithes: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDIC_OF_TITHES,
        "Syndic of Tithes",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::extort())
}
