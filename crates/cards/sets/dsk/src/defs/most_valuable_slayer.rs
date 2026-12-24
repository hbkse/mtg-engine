use crate::helpers::*;
use crate::ids::MOST_VALUABLE_SLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Most Valuable Slayer: Whenever you attack, target attacking creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOST_VALUABLE_SLAYER,
        "Most Valuable Slayer",
        "{3}{R}",
        &["Human", "Warrior"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            pump_and_grant(0, 1, 0, Keyword::FirstStrike),
        )
        .with_text("Whenever you attack, target attacking creature gets +1/+0 and gains first strike until end of turn."),
    )
}
