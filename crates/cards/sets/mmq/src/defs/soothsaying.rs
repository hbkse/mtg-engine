use crate::helpers::*;
use crate::ids::SOOTHSAYING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};

// Soothsaying: {3}{U}{U}: Shuffle your library.
// {X}: Look at the top X cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOOTHSAYING, "Soothsaying", "{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}{U}")],
                vec![],
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("{3}{U}{U}: Shuffle your library."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}")],
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::X),
                    },
                    position: LibraryPosition::TopInAnyOrder,
                },
            )
            .with_text(
                "{X}: Look at the top X cards of your library, then put them back in any order.",
            ),
        )
}
