use crate::helpers::*;
use crate::ids::PHYREXIAN_VIVISECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Phyrexian Vivisector: Whenever a creature you control dies, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_VIVISECTOR,
        "Phyrexian Vivisector",
        "{1}{B}",
        &["Phyrexian", "Human"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever a creature you control dies, scry 1."),
    )
}
