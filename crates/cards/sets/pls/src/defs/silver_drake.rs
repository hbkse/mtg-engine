use crate::helpers::*;
use crate::ids::SILVER_DRAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Silver Drake: Flying
// When this creature enters, return a white or blue creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_DRAKE, "Silver Drake", "{1}{W}{U}", &["Drake"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::White).color(Color::Blue),
            "When this creature enters, return a white or blue creature you control to its owner's hand.",
        ))
}
