use crate::helpers::*;
use crate::ids::KADENAS_SILENCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kadena's Silencer: When this creature is turned face up, counter all abilities your opponents control.
// Megamorph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KADENAS_SILENCER,
        "Kadena's Silencer",
        "{1}{U}",
        &["Snake", "Wizard"],
        2,
        1,
    )
    .with_ability(when_turned_face_up(
        vec![],
        Effect::counter_all(None, Some(Who::Opponent)),
        "When this creature is turned face up, counter all abilities your opponents control.",
    ))
    .with_ability(Ability::megamorph("{1}{U}"))
}
