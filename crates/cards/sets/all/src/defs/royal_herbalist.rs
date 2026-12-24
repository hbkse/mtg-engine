use crate::helpers::*;
use crate::ids::ROYAL_HERBALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Royal Herbalist: {2}, Exile the top card of your library: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROYAL_HERBALIST,
        "Royal Herbalist",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::ExileTopOfLibrary(1)],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{2}, Exile the top card of your library: You gain 1 life."),
    )
}
