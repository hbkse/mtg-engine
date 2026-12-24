use crate::helpers::*;
use crate::ids::CORRUPT_COURT_OFFICIAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Corrupt Court Official: When this creature enters, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORRUPT_COURT_OFFICIAL,
        "Corrupt Court Official",
        "{1}{B}",
        &["Human", "Advisor"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target opponent discards a card."),
    )
}
