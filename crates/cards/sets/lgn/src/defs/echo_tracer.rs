use crate::helpers::*;
use crate::ids::ECHO_TRACER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Echo Tracer: Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECHO_TRACER,
        "Echo Tracer",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        Effect::ReturnToHand(Objects::Target(0)),
        "When this creature is turned face up, return target creature to its owner's hand.",
    ))
}
