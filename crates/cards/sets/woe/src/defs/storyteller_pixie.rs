use crate::ids::STORYTELLER_PIXIE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Storyteller Pixie: Flying
// Whenever you cast an Adventure spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORYTELLER_PIXIE,
        "Storyteller Pixie",
        "{3}{U}",
        &["Faerie", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 716.3b: a spell cast as an Adventure is an Adventure spell.
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Adventure")),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an Adventure spell, draw a card."),
    )
}
