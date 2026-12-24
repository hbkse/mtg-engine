use crate::ids::AMASS_THE_COMPONENTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Amass the Components: Draw three cards, then put a card from your hand on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AMASS_THE_COMPONENTS, "Amass the Components", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().you_own(),
                1,
            )
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
