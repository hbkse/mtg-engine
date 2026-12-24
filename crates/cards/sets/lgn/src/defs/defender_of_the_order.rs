use crate::helpers::*;
use crate::ids::DEFENDER_OF_THE_ORDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Defender of the Order: Morph {W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, creatures you control get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFENDER_OF_THE_ORDER,
        "Defender of the Order",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .with_ability(Ability::morph("{W}{W}"))
    .with_ability(when_turned_face_up(
        vec![],
        pump_team(0, 2),
        "When this creature is turned face up, creatures you control get +0/+2 until end of turn.",
    ))
}
