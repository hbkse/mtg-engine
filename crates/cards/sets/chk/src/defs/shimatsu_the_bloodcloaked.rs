use crate::ids::SHIMATSU_THE_BLOODCLOAKED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Shimatsu the Bloodcloaked: As Shimatsu enters, sacrifice any number of permanents. Shimatsu enters with that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMATSU_THE_BLOODCLOAKED,
        "Shimatsu the Bloodcloaked",
        "{3}{R}",
        &["Demon", "Spirit"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::as_enters_sacrifice(ObjectFilter::permanent(), 1))
}
