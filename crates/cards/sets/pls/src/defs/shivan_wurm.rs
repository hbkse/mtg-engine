use crate::helpers::*;
use crate::ids::SHIVAN_WURM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Shivan Wurm: Trample
// When this creature enters, return a red or green creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIVAN_WURM, "Shivan Wurm", "{3}{R}{G}", &["Wurm"], 7, 7)
        .with_keywords(&[Keyword::Trample])
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Red).color(Color::Green),
            "When this creature enters, return a red or green creature you control to its owner's hand.",
        ))
}
