use crate::helpers::*;
use crate::ids::CAVALRY_DRILLMASTER;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Cavalry Drillmaster: When this creature enters, target creature gets +2/+0 and gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALRY_DRILLMASTER,
        "Cavalry Drillmaster",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            pump_and_grant(0, 2, 0, FirstStrike),
        )
        .with_text("When this creature enters, target creature gets +2/+0 and gains first strike until end of turn."),
    )
}
