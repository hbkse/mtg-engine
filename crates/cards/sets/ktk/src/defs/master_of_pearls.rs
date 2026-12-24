use crate::helpers::*;
use crate::ids::MASTER_OF_PEARLS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Master of Pearls: Morph {3}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_PEARLS,
        "Master of Pearls",
        "{1}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_ability(Ability::morph("{3}{W}{W}"))
    .with_ability(
        Ability::triggered(Trigger::turned_face_up(), vec![], pump_team(2, 2))
            .with_text("When this creature is turned face up, creatures you control get +2/+2 until end of turn."),
    )
}
