use crate::helpers::*;
use crate::ids::DARU_MENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daru Mender: Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_MENDER,
        "Daru Mender",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::morph("{W}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        Effect::regenerate(Objects::Target(0)),
        "When this creature is turned face up, regenerate target creature.",
    ))
}
