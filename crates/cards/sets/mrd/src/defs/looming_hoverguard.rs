use crate::helpers::*;
use crate::ids::LOOMING_HOVERGUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Looming Hoverguard: Flying
// When this creature enters, put target artifact on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOMING_HOVERGUARD,
        "Looming Hoverguard",
        "{4}{U}{U}",
        &["Drone"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("When this creature enters, put target artifact on top of its owner's library."),
    )
}
