use crate::ids::NAGA_ORACLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Naga Oracle: When this creature enters, surveil 3. (Look at the top three cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAGA_ORACLE,
        "Naga Oracle",
        "{3}{U}",
        &["Snake", "Cleric"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::surveil(3))
            .with_text("When this creature enters, surveil 3."),
    )
}
