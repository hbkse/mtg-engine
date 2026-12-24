use crate::helpers::*;
use crate::ids::WINGBEAT_WARRIOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wingbeat Warrior: Flying
// Morph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGBEAT_WARRIOR,
        "Wingbeat Warrior",
        "{2}{W}",
        &["Bird", "Soldier", "Warrior"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{2}{W}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        "When this creature is turned face up, target creature gains first strike until end of turn.",
    ))
}
