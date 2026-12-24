use crate::ids::ELVEN_WARHOUNDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Elven Warhounds: Whenever this creature becomes blocked by a creature, put that creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVEN_WARHOUNDS, "Elven Warhounds", "{3}{G}", &["Dog"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::Triggering,
                    position: LibraryPosition::Top,
                },
            )
            .with_text("Whenever this creature becomes blocked by a creature, put that creature on top of its owner's library."),
        )
}
