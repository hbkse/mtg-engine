use crate::helpers::*;
use crate::ids::LINDEN_THE_STEADFAST_QUEEN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Linden, the Steadfast Queen: Vigilance. Whenever a white creature you control attacks, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LINDEN_THE_STEADFAST_QUEEN,
        "Linden, the Steadfast Queen",
        "{W}{W}{W}",
        &["Human", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().color(Color::White)),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a white creature you control attacks, you gain 1 life."),
    )
}
