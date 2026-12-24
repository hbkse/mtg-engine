use crate::helpers::*;
use crate::ids::MELDWEB_CURATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Meldweb Curator: When this creature enters, put up to one target instant or sorcery card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELDWEB_CURATOR,
        "Meldweb Curator",
        "{3}{U}",
        &["Phyrexian", "Wizard"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("When this creature enters, put up to one target instant or sorcery card from your graveyard on top of your library."),
    )
}
