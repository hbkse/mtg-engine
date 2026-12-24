use crate::ids::FALLOWSAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fallowsage: Whenever this creature becomes tapped, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALLOWSAGE,
        "Fallowsage",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature becomes tapped, you may draw a card."),
    )
}
