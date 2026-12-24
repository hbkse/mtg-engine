use crate::helpers::*;
use crate::ids::SKIRSDAG_SUPPLICANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Skirsdag Supplicant: {B}, {T}, Discard a card: Each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRSDAG_SUPPLICANT,
        "Skirsdag Supplicant",
        "{2}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            lose(2, PlayerRef::EachPlayer),
        )
        .with_text("{B}, {T}, Discard a card: Each player loses 2 life."),
    )
}
