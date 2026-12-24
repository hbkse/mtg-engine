use crate::ids::SIGILED_STARFISH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sigiled Starfish: {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGILED_STARFISH,
        "Sigiled Starfish",
        "{1}{U}",
        &["Starfish"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::scry(1)).with_text("{T}: Scry 1."),
    )
}
