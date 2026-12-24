use crate::ids::PHANTASMAL_DREADMAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Dreadmaw: Trample
// When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_DREADMAW,
        "Phantasmal Dreadmaw",
        "{2}{U}{U}",
        &["Dinosaur", "Illusion"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
