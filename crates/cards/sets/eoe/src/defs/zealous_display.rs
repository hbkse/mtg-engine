use crate::helpers::*;
use crate::ids::ZEALOUS_DISPLAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Zealous Display: Creatures you control get +2/+0 until end of turn. If it's not your turn, untap those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZEALOUS_DISPLAY, "Zealous Display", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 0),
            // "Those creatures": the set is the same, nothing happens in between.
            Effect::when(
                Condition::Not(Box::new(Condition::YourTurn)),
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ),
        ]),
    )
}
