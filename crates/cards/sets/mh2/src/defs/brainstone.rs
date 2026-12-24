use crate::helpers::*;
use crate::ids::BRAINSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Brainstone: {2}, {T}, Sacrifice this artifact: Draw three cards, then put two cards from your hand on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRAINSTONE, "Brainstone", "{1}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_control(),
                    2,
                )
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: Draw three cards, then put two cards from your hand on top of your library in any order."),
    )
}
