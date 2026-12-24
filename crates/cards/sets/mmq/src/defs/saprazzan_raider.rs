use crate::ids::SAPRAZZAN_RAIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Saprazzan Raider: When this creature becomes blocked, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAPRAZZAN_RAIDER,
        "Saprazzan Raider",
        "{2}{U}",
        &["Merfolk"],
        1,
        2,
    )
    .with_ability(
        // Rule 509.3c: once, however many creatures block it.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this creature becomes blocked, return it to its owner's hand."),
    )
}
