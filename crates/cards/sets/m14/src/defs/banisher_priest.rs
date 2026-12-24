use crate::ids::BANISHER_PRIEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Banisher Priest: When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANISHER_PRIEST,
        "Banisher Priest",
        "{1}{W}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
}
