use crate::helpers::*;
use crate::ids::IMPERIAL_HELLKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Imperial Hellkite: Flying
// Morph {6}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_HELLKITE,
        "Imperial Hellkite",
        "{5}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{6}{R}{R}"))
    .with_ability(when_turned_face_up(
        vec![],
        may_search_to_hand(library_card("Dragon")),
        "When this creature is turned face up, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.",
    ))
}
