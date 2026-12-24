use crate::helpers::*;
use crate::ids::FATED_RETRIBUTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Fated Retribution: Destroy all creatures and planeswalkers. If it's your turn, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATED_RETRIBUTION, "Fated Retribution", "{4}{W}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(creature_or_planeswalker())),
            Effect::when(Condition::YourTurn, Effect::scry(2)),
        ]),
    )
}
