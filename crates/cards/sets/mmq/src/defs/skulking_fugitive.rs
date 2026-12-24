use crate::ids::SKULKING_FUGITIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skulking Fugitive: When this creature becomes the target of a spell or ability, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULKING_FUGITIVE,
        "Skulking Fugitive",
        "{2}{B}",
        &["Horror", "Mercenary"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
}
