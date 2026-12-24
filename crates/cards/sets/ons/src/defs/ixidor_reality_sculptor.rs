use crate::helpers::*;
use crate::ids::IXIDOR_REALITY_SCULPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ixidor, Reality Sculptor: Face-down creatures get +1/+1.
// {2}{U}: Turn target face-down creature face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IXIDOR_REALITY_SCULPTOR,
        "Ixidor, Reality Sculptor",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::creature().face_down(true),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::object(ObjectFilter::creature().face_down(true))],
            Effect::TurnFaceUp(Objects::Target(0)),
        )
        .with_text("{2}{U}: Turn target face-down creature face up."),
    )
}
