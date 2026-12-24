use crate::helpers::*;
use crate::ids::HIGH_FAE_NEGOTIATOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// High Fae Negotiator: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Flying
// When this creature enters, if it was bargained, each opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIGH_FAE_NEGOTIATOR,
        "High Fae Negotiator",
        "{3}{B}{B}",
        &["Faerie", "Warlock"],
        3,
        5,
    )
    .with_ability(Ability::bargain())
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![],
            drain(3),
        )
        .with_text("When this creature enters, if it was bargained, each opponent loses 3 life and you gain 3 life."),
    )
}
