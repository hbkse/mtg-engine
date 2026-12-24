use crate::ids::FIRMAMENT_SAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Firmament Sage: If it's neither day nor night, it becomes day as this creature enters.
// Whenever day becomes night or night becomes day, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRMAMENT_SAGE,
        "Firmament Sage",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    // Rule 732.1.
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
    // Rule 732.1a.
    .with_ability(
        Ability::triggered(Trigger::day_night_changes(), vec![], Effect::draw(1))
            .with_text("Whenever day becomes night or night becomes day, draw a card."),
    )
}
