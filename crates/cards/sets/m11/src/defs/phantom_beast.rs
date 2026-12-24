use crate::ids::PHANTOM_BEAST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantom Beast: When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_BEAST,
        "Phantom Beast",
        "{3}{U}",
        &["Illusion", "Beast"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
