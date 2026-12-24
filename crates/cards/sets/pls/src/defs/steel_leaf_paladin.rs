use crate::helpers::*;
use crate::ids::STEEL_LEAF_PALADIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Steel Leaf Paladin: First strike
// When this creature enters, return a green or white creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_LEAF_PALADIN, "Steel Leaf Paladin", "{4}{G}{W}", &["Elf", "Knight"], 4, 4)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Green).color(Color::White),
            "When this creature enters, return a green or white creature you control to its owner's hand.",
        ))
}
