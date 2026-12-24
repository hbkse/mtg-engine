use crate::helpers::*;
use crate::ids::MOLDERVINE_RECLAMATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Moldervine Reclamation: Whenever a creature you control dies, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        MOLDERVINE_RECLAMATION,
        "Moldervine Reclamation",
        "{3}{B}{G}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("Whenever a creature you control dies, you gain 1 life and draw a card."),
    )
}
