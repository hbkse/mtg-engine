use crate::helpers::*;
use crate::ids::VAMPIRE_NEONATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Vampire Neonate: {2}, {T}: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_NEONATE,
        "Vampire Neonate",
        "{B}",
        &["Vampire"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], drain_that_much(1))
            .with_text("{2}, {T}: Each opponent loses 1 life and you gain 1 life."),
    )
}
