use crate::helpers::*;
use crate::ids::VOIDMAGE_APPRENTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Voidmage Apprentice: Morph {2}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDMAGE_APPRENTICE,
        "Voidmage Apprentice",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::morph("{2}{U}{U}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::spell()],
        Effect::counter(0),
        "When this creature is turned face up, counter target spell.",
    ))
}
