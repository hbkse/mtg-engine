use crate::helpers::*;
use crate::ids::RUMMAGING_WIZARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rummaging Wizard: {2}{U}: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUMMAGING_WIZARD,
        "Rummaging Wizard",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{U}")], vec![], Effect::surveil(1))
            .with_text("{2}{U}: Surveil 1."),
    )
}
