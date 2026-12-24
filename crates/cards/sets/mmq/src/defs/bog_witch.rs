use crate::helpers::*;
use crate::ids::BOG_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Bog Witch: {B}, {T}, Discard a card: Add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_WITCH,
        "Bog Witch",
        "{2}{B}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    // Rule 605.1a: a mana ability, discard cost and all.
    .with_ability(Ability::mana_ability(
        vec![mana("{B}"), Cost::Tap, Cost::DiscardCard],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; 3])),
    ))
}
