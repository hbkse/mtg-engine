use crate::helpers::*;
use crate::ids::SOOTHSAYER_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Soothsayer Adept: {1}{U}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOOTHSAYER_ADEPT,
        "Soothsayer Adept",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![],
            draw_then_discard(1, 1),
        )
        .with_text("{1}{U}, {T}: Draw a card, then discard a card."),
    )
}
