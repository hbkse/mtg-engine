use crate::helpers::*;
use crate::ids::SHALESKIN_PLOWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shaleskin Plower: Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHALESKIN_PLOWER,
        "Shaleskin Plower",
        "{3}{R}",
        &["Beast"],
        3,
        2,
    )
    .with_ability(Ability::morph("{4}{R}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
        "When this creature is turned face up, destroy target land.",
    ))
}
