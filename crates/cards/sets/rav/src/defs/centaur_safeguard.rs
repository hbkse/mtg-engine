use crate::ids::CENTAUR_SAFEGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Centaur Safeguard: ({G/W} can be paid with either {G} or {W}.)
// When this creature dies, you may gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_SAFEGUARD,
        "Centaur Safeguard",
        "{2}{G/W}",
        &["Centaur", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::gain_life(3)),
        })
        .with_text("When this creature dies, you may gain 3 life."),
    )
}
