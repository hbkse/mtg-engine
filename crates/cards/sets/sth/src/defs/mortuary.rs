use crate::ids::MORTUARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mortuary: Whenever a creature is put into your graveyard from the battlefield, put that card on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MORTUARY, "Mortuary", "{3}{B}")
        // Rule 400.3: "your graveyard" is its owner's.
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().you_own()),
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::Top,
                },
            )
            .with_text("Whenever a creature is put into your graveyard from the battlefield, put that card on top of your library."),
        )
}
