use crate::helpers::*;
use crate::ids::ELIM_GARAK_SIMPLE_TAILOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Elim Garak, Simple Tailor: Menace
// Whenever you face a dilemma, each opponent loses 2 life and you gain 2 life. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELIM_GARAK_SIMPLE_TAILOR,
        "Elim Garak, Simple Tailor",
        "{2}{B}",
        &["Cardassian", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        // Rule 700.17.
        Ability::triggered(Trigger::faces_dilemma(Who::You), vec![], drain(2)).with_text(
            "Whenever you face a dilemma, each opponent loses 2 life and you gain 2 life.",
        ),
    )
}
