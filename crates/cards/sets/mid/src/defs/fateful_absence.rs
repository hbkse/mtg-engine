use crate::helpers::*;
use crate::ids::FATEFUL_ABSENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fateful Absence: Destroy target creature or planeswalker. Its controller investigates. (They create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATEFUL_ABSENCE, "Fateful Absence", "{1}{W}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 701.16a: its controller (as it last existed) creates a Clue.
            Effect::create_tokens_for(
                PlayerRef::ControllerOfTarget(0),
                token("mid", token_ids::CLUE),
                Amount::Fixed(1),
            ),
        ]),
    )
}
