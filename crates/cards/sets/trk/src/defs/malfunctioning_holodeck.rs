use crate::helpers::*;
use crate::ids::MALFUNCTIONING_HOLODECK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Malfunctioning Holodeck: Ward {2} (Whenever this artifact becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MALFUNCTIONING_HOLODECK, "Malfunctioning Holodeck", "{2}{W}")
        .with_ability(Ability::ward("{2}", 0))
        // Rule 610.3.
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield."),
        )
}
