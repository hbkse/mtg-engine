use crate::helpers::*;
use crate::ids::FURTIVE_ANALYST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Furtive Analyst: Vigilance
// {2}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURTIVE_ANALYST,
        "Furtive Analyst",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("{2}, {T}: Draw a card, then discard a card."),
    )
}
