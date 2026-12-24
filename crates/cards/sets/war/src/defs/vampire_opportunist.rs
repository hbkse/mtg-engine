use crate::helpers::*;
use crate::ids::VAMPIRE_OPPORTUNIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Vampire Opportunist: {6}{B}: Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_OPPORTUNIST,
        "Vampire Opportunist",
        "{1}{B}",
        &["Vampire"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{6}{B}")], vec![], drain(2))
            .with_text("{6}{B}: Each opponent loses 2 life and you gain 2 life."),
    )
}
