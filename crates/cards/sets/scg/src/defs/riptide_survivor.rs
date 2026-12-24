use crate::helpers::*;
use crate::ids::RIPTIDE_SURVIVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Riptide Survivor: Morph {1}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, discard two cards, then draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_SURVIVOR,
        "Riptide Survivor",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::morph("{1}{U}{U}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::seq(vec![discard(2), Effect::draw(3)]),
        "When this creature is turned face up, discard two cards, then draw three cards.",
    ))
}
