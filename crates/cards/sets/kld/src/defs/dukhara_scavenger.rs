use crate::ids::DUKHARA_SCAVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dukhara Scavenger: When this creature enters, you may put target artifact or creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUKHARA_SCAVENGER,
        "Dukhara Scavenger",
        "{5}{B}",
        &["Crocodile"],
        4,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Creature]),
            )],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }),
            },
        )
        .with_text("When this creature enters, you may put target artifact or creature card from your graveyard on top of your library."),
    )
}
