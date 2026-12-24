use crate::ids::SINISTER_STARFISH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sinister Starfish: {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINISTER_STARFISH,
        "Sinister Starfish",
        "{1}{B}",
        &["Starfish"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::surveil(1))
            .with_text("{T}: Surveil 1."),
    )
}
