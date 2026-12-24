use crate::ids::PHANTASMAL_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Dragon: Flying
// When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_DRAGON,
        "Phantasmal Dragon",
        "{2}{U}{U}",
        &["Dragon", "Illusion"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
