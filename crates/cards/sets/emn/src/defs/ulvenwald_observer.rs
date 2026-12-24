use crate::helpers::*;
use crate::ids::ULVENWALD_OBSERVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ulvenwald Observer: Whenever a creature you control with toughness 4 or greater dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULVENWALD_OBSERVER,
        "Ulvenwald Observer",
        "{4}{G}{G}",
        &["Treefolk"],
        6,
        6,
    )
    .with_ability(
        // Rule 603.10a: judged as it last existed on the battlefield.
        Ability::triggered(
            Trigger::dies(creatures_you_control().min_toughness(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever a creature you control with toughness 4 or greater dies, draw a card.",
        ),
    )
}
