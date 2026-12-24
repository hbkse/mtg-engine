use crate::helpers::*;
use crate::ids::BLOODSTOKE_HOWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bloodstoke Howler: Morph {6}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, Beast creatures you control get +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODSTOKE_HOWLER,
        "Bloodstoke Howler",
        "{5}{R}",
        &["Beast"],
        3,
        4,
    )
    .with_ability(Ability::morph("{6}{R}"))
    .with_ability(when_turned_face_up(
        vec![],
        Effect::pump(
            Objects::Matching(creatures_of_type("Beast").you_control()),
            3,
            0,
        ),
        "When this creature is turned face up, Beast creatures you control get +3/+0 until end of turn.",
    ))
}
