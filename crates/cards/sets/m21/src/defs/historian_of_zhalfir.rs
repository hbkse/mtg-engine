use crate::helpers::*;
use crate::ids::HISTORIAN_OF_ZHALFIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Historian of Zhalfir: Whenever this creature attacks, if you control a Teferi planeswalker, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HISTORIAN_OF_ZHALFIR,
        "Historian of Zhalfir",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(planeswalker().subtype("Teferi"), 1),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever this creature attacks, if you control a Teferi planeswalker, draw a card.",
        ),
    )
}
