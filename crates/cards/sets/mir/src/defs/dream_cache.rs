use crate::ids::DREAM_CACHE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dream Cache: Draw three cards, then put two cards from your hand both on top of your library or both on the bottom of your library.
pub fn card() -> CardDefinition {
    let put = |position| Effect::PutIntoLibrary {
        what: Objects::named("chosen"),
        position,
    };
    CardDefinition::sorcery(DREAM_CACHE, "Dream Cache", "{2}{U}").spell(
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
            Effect::ChoiceOf(vec![
                put(LibraryPosition::TopArrangedByOwner).worded("Both on top of your library"),
                put(LibraryPosition::BottomArrangedByOwner)
                    .worded("Both on the bottom of your library"),
            ]),
        ]),
    )
}
