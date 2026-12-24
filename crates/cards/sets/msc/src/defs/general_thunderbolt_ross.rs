use crate::helpers::*;
use crate::ids::GENERAL_THUNDERBOLT_ROSS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// General Thunderbolt Ross: First strike
// Battalion — Whenever General Thunderbolt Ross and at least two other creatures attack, attacking creatures get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERAL_THUNDERBOLT_ROSS,
        "General Thunderbolt Ross",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            battalion(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().attacking()),
                1,
                0,
            ),
        )
        .with_text("Battalion — Whenever General Thunderbolt Ross and at least two other creatures attack, attacking creatures get +1/+0 until end of turn."),
    )
}
