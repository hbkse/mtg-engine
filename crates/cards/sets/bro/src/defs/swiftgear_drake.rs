use crate::ids::SWIFTGEAR_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swiftgear Drake: Flying, haste
// When this creature enters, put up to one target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWIFTGEAR_DRAKE, "Swiftgear Drake", "{5}", &["Drake"], 2, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("When this creature enters, put up to one target card from a graveyard on the bottom of its owner's library."),
        )
}
