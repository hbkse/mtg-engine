use crate::ids::PHANTASMAL_BEAR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Bear: When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_BEAR,
        "Phantasmal Bear",
        "{U}",
        &["Bear", "Illusion"],
        2,
        2,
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
