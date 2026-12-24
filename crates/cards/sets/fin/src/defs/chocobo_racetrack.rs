use crate::helpers::{landfall, token};
use crate::ids::CHOCOBO_RACETRACK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chocobo Racetrack: Landfall — Whenever a land you control enters, create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHOCOBO_RACETRACK, "Chocobo Racetrack", "{3}{G}{G}").with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("fin", token_ids::BIRD_2_2_GREEN), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 2/2 green Bird creature token with \"Whenever a land you control enters, this token gets +1/+0 until end of turn.\""),
    )
}
