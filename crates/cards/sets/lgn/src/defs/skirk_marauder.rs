use crate::helpers::*;
use crate::ids::SKIRK_MARAUDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirk Marauder: Morph {2}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, it deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_MARAUDER,
        "Skirk Marauder",
        "{1}{R}",
        &["Goblin"],
        2,
        1,
    )
    .with_ability(Ability::morph("{2}{R}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::any_target()],
        Effect::damage(2, 0),
        "When this creature is turned face up, it deals 2 damage to any target.",
    ))
}
