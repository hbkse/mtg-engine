use crate::helpers::*;
use crate::ids::VALERON_WARDENS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Valeron Wardens: Renown 2 (When this creature deals combat damage to a player, if it isn't renowned, put two +1/+1 counters on it and it becomes renowned.)
// Whenever a creature you control becomes renowned, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALERON_WARDENS,
        "Valeron Wardens",
        "{2}{G}",
        &["Human", "Monk"],
        1,
        3,
    )
    .with_ability(Ability::renown(2))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_renowned(creatures_you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control becomes renowned, draw a card."),
    )
}
