use crate::helpers::*;
use crate::ids::CABAL_RITUAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Cabal Ritual: Add {B}{B}{B}.
// Threshold — Add {B}{B}{B}{B}{B} instead if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    let black = |n: usize| Effect::produce(ManaProduce::Fixed(vec![ManaType::Black; n]));
    CardDefinition::instant(CABAL_RITUAL, "Cabal Ritual", "{1}{B}")
        .spell(vec![], Effect::if_else(threshold(), black(5), black(3)))
}
