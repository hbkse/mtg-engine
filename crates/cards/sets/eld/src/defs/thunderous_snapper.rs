use crate::ids::THUNDEROUS_SNAPPER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thunderous Snapper: Whenever you cast a spell with mana value 5 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDEROUS_SNAPPER,
        "Thunderous Snapper",
        "{G/U}{G/U}{G/U}{G/U}",
        &["Turtle", "Hydra"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().min_mana_value(5)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, draw a card."),
    )
}
