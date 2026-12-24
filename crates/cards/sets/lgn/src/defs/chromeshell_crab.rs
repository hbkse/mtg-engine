use crate::helpers::*;
use crate::ids::CHROMESHELL_CRAB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chromeshell Crab: Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may exchange control of target creature you control and target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROMESHELL_CRAB,
        "Chromeshell Crab",
        "{4}{U}",
        &["Crab", "Beast"],
        3,
        3,
    )
    .with_ability(Ability::morph("{4}{U}"))
    .with_ability(when_turned_face_up(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::creature().opponent_controls(),
        ],
        may(Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        }),
        "When this creature is turned face up, you may exchange control of target creature you control and target creature an opponent controls.",
    ))
}
