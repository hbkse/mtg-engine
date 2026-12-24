use crate::ids::BRAINSTORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Brainstorm: Draw three cards, then put two cards from your hand on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRAINSTORM, "Brainstorm", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand().you_control(),
                count: Amount::Fixed(2),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
