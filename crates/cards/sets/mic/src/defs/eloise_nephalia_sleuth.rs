use crate::helpers::*;
use crate::ids::ELOISE_NEPHALIA_SLEUTH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Eloise, Nephalia Sleuth: Whenever another creature you control dies, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a token, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELOISE_NEPHALIA_SLEUTH,
        "Eloise, Nephalia Sleuth",
        "{3}{U}{B}",
        &["Human", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever another creature you control dies, investigate."),
    )
    // Rule 701.21a: the sacrificed permanent as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().token(true).you_control()),
            vec![],
            Effect::surveil(1),
        )
        .with_text("Whenever you sacrifice a token, surveil 1."),
    )
}
