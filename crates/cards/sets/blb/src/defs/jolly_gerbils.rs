use crate::ids::JOLLY_GERBILS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jolly Gerbils: Whenever you give a gift, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLLY_GERBILS,
        "Jolly Gerbils",
        "{1}{W}",
        &["Hamster", "Citizen"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::gives_gift(Who::You), vec![], Effect::draw(1))
            .with_text("Whenever you give a gift, draw a card."),
    )
}
