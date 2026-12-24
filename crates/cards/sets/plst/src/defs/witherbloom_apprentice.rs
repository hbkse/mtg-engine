use crate::helpers::*;
use crate::ids::WITHERBLOOM_APPRENTICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Witherbloom Apprentice: Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITHERBLOOM_APPRENTICE,
        "Witherbloom Apprentice",
        "{B}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], drain(1))
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 1 life and you gain 1 life."),
    )
}
