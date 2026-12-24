use crate::ids::CHANCELLOR_OF_TALES;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chancellor of Tales: Flying
// Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCELLOR_OF_TALES,
        "Chancellor of Tales",
        "{3}{U}",
        &["Faerie", "Advisor"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 716.3b: a spell cast as an Adventure is an Adventure spell.
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Adventure")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
            },
        )
        .with_text("Whenever you cast an Adventure spell, you may copy it. You may choose new targets for the copy."),
    )
}
