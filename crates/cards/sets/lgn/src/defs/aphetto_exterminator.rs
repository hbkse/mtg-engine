use crate::helpers::*;
use crate::ids::APHETTO_EXTERMINATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aphetto Exterminator: Morph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHETTO_EXTERMINATOR,
        "Aphetto Exterminator",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        1,
    )
    .with_ability(Ability::morph("{3}{B}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        Effect::pump(0, -3, -3),
        "When this creature is turned face up, target creature gets -3/-3 until end of turn.",
    ))
}
