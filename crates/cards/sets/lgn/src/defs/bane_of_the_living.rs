use crate::helpers::*;
use crate::ids::BANE_OF_THE_LIVING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bane of the Living: Morph {X}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, all creatures get -X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANE_OF_THE_LIVING,
        "Bane of the Living",
        "{2}{B}{B}",
        &["Insect"],
        4,
        3,
    )
    .with_ability(Ability::morph("{X}{B}{B}"))
    .with_ability(when_turned_face_up(
        vec![],
        pump_by(
            Objects::Matching(ObjectFilter::creature()),
            Amount::Scaled(Box::new(Amount::X), -1),
            Amount::Scaled(Box::new(Amount::X), -1),
        ),
        "When this creature is turned face up, all creatures get -X/-X until end of turn.",
    ))
}
