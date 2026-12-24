use crate::helpers::*;
use crate::ids::MIRRIS_GUILE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Mirri's Guile: At the beginning of your upkeep, you may look at the top three cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIRRIS_GUILE, "Mirri's Guile", "{G}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    },
                    position: LibraryPosition::TopInAnyOrder,
                }),
            },
        )
        .with_text("At the beginning of your upkeep, you may look at the top three cards of your library, then put them back in any order."),
    )
}
