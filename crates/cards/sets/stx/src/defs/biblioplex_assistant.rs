use crate::helpers::*;
use crate::ids::BIBLIOPLEX_ASSISTANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Biblioplex Assistant: Flying
// When this creature enters, put up to one target instant or sorcery card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BIBLIOPLEX_ASSISTANT, "Biblioplex Assistant", "{4}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Gargoyle"])
        .with_pt(2, 1)
        .with_keywords(&[Keyword::Flying])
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
