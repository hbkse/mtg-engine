use crate::ids::SEE_BEYOND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// See Beyond: Draw two cards, then shuffle a card from your hand into your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEE_BEYOND, "See Beyond", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            // Any card in hand, not only a drawn one (ruling).
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().you_own(),
                1,
            )
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
