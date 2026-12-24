use crate::helpers::*;
use crate::ids::DUSKSHELL_CRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Duskshell Crawler: When this creature enters, put a +1/+1 counter on target creature.
// Each creature you control with a +1/+1 counter on it has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKSHELL_CRAWLER,
        "Duskshell Crawler",
        "{1}{G}",
        &["Insect"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        Keyword::Trample,
    ))
}
