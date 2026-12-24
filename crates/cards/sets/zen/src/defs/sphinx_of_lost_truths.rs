use crate::helpers::*;
use crate::ids::SPHINX_OF_LOST_TRUTHS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Sphinx of Lost Truths: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Flying
// When this creature enters, draw three cards. Then if it wasn't kicked, discard three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_LOST_TRUTHS,
        "Sphinx of Lost Truths",
        "{3}{U}{U}",
        &["Sphinx"],
        3,
        5,
    )
    .with_ability(Ability::kicker("{1}{U}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            Effect::when(Condition::Not(Box::new(Condition::Kicked)), discard(3)),
        ]))
        .with_text("When this creature enters, draw three cards. Then if it wasn't kicked, discard three cards."),
    )
}
