use crate::helpers::*;
use crate::ids::PATRON_OF_THE_WILD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Patron of the Wild: Morph {2}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATRON_OF_THE_WILD,
        "Patron of the Wild",
        "{G}",
        &["Elf"],
        1,
        1,
    )
    .with_ability(Ability::morph("{2}{G}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        Effect::pump(0, 3, 3),
        "When this creature is turned face up, target creature gets +3/+3 until end of turn.",
    ))
}
