use crate::ids::JACKALOPE_HERD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jackalope Herd: When you cast a spell, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACKALOPE_HERD,
        "Jackalope Herd",
        "{3}{G}",
        &["Rabbit", "Beast"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When you cast a spell, return this creature to its owner's hand."),
    )
}
