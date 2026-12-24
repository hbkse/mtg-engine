use crate::ids::PHANTASMAL_SHIELDBACK;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Phantasmal Shieldback: When this creature becomes the target of a spell or ability, sacrifice it.
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_SHIELDBACK,
        "Phantasmal Shieldback",
        "{U}",
        &["Turtle", "Illusion"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature becomes the target of a spell or ability, sacrifice it."),
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
