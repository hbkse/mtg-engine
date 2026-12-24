use crate::ids::HOUND_OF_GRISELBRAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hound of Griselbrand: Double strike
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOUND_OF_GRISELBRAND,
        "Hound of Griselbrand",
        "{2}{R}{R}",
        &["Elemental", "Dog"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::undying())
}
