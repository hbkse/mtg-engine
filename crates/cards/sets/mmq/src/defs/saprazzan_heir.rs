use crate::ids::SAPRAZZAN_HEIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Saprazzan Heir: Whenever this creature becomes blocked, you may draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAPRAZZAN_HEIR,
        "Saprazzan Heir",
        "{1}{U}",
        &["Merfolk"],
        1,
        1,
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
            Effect::Optional {
                effect: Box::new(Effect::draw(3)),
            },
        )
        .with_text("Whenever this creature becomes blocked, you may draw three cards."),
    )
}
