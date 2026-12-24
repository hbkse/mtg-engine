use crate::helpers::*;
use crate::ids::LIEGE_OF_THE_AXE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Liege of the Axe: Vigilance
// Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIEGE_OF_THE_AXE,
        "Liege of the Axe",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::morph("{1}{W}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::Untap(Objects::This),
        "When this creature is turned face up, untap it.",
    ))
}
