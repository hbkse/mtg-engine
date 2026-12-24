use crate::helpers::*;
use crate::ids::OBSIDIAN_ORDER_OPERATIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Obsidian Order Operative: Whenever you face a dilemma, each opponent loses 1 life and you gain 1 life. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSIDIAN_ORDER_OPERATIVE,
        "Obsidian Order Operative",
        "{3}{B}",
        &["Cardassian", "Officer", "Spy"],
        2,
        5,
    )
    .with_ability(
        // Rule 700.17.
        Ability::triggered(Trigger::faces_dilemma(Who::You), vec![], drain(1)).with_text(
            "Whenever you face a dilemma, each opponent loses 1 life and you gain 1 life.",
        ),
    )
}
