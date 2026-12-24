use crate::helpers::*;
use crate::ids::DEADEYE_HARPOONER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deadeye Harpooner: Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, destroy target tapped creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_HARPOONER,
        "Deadeye Harpooner",
        "{2}{W}",
        &["Dwarf", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![TargetSpec::object(
                ObjectFilter::creature().tapped(true).opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, destroy target tapped creature an opponent controls."),
    )
}
