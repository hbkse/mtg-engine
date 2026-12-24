use crate::ids::WATCHER_OF_THE_ROOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Watcher of the Roost: Flying
// Morph—Reveal a white card in your hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_OF_THE_ROOST,
        "Watcher of the Roost",
        "{2}{W}",
        &["Bird", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 702.37a, 701.20a.
    .with_ability(Ability::morph_reveal(
        ObjectFilter::card_in_hand().color(Color::White),
    ))
    .with_ability(
        Ability::triggered(Trigger::turned_face_up(), vec![], Effect::gain_life(2))
            .with_text("When this creature is turned face up, you gain 2 life."),
    )
}
