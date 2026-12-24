use crate::helpers::*;
use crate::ids::COUNTLESS_GEARS_RENEGADE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Countless Gears Renegade: Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COUNTLESS_GEARS_RENEGADE,
        "Countless Gears Renegade",
        "{1}{W}",
        &["Dwarf", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![],
            Effect::create_tokens(token("aer", token_ids::SERVO), 1),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, create a 1/1 colorless Servo artifact creature token."),
    )
}
