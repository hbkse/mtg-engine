use crate::helpers::{control_at_least, creatures_you_control};
use crate::ids::FAERIE_MISCREANT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Faerie Miscreant: Flying
// When this creature enters, if you control another creature named Faerie Miscreant, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_MISCREANT,
        "Faerie Miscreant",
        "{U}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                creatures_you_control().other().named("Faerie Miscreant"),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control another creature named Faerie Miscreant, draw a card."),
    )
}
