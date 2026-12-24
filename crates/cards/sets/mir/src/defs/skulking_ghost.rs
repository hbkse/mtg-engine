use crate::ids::SKULKING_GHOST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skulking Ghost: Flying
// When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULKING_GHOST,
        "Skulking Ghost",
        "{1}{B}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
