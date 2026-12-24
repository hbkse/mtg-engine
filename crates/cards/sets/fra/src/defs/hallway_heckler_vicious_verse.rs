use crate::helpers::*;
use crate::ids::HALLWAY_HECKLER_VICIOUS_VERSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hallway Heckler: This creature enters prepared. {T}, Discard a card: Draw a card.
// // Vicious Verse: Vicious Verse deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HALLWAY_HECKLER_VICIOUS_VERSE,
        "Hallway Heckler",
        "{2}{R}",
        &["Elemental", "Sorcerer"],
        2,
        3,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
    .with_prepare_spell(vicious_verse(HALLWAY_HECKLER_VICIOUS_VERSE))
}
