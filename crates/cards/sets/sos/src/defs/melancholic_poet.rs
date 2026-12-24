use crate::helpers::*;
use crate::ids::MELANCHOLIC_POET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Melancholic Poet: Repartee — Whenever you cast an instant or sorcery spell that targets a creature, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MELANCHOLIC_POET, "Melancholic Poet", "{1}{B}", &["Elf", "Bard"], 2, 2)
        .with_ability(
            Ability::triggered(repartee(), vec![], drain(1))
                .with_text("Repartee — Whenever you cast an instant or sorcery spell that targets a creature, each opponent loses 1 life and you gain 1 life."),
        )
}
