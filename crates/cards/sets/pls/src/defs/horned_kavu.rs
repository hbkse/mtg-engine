use crate::helpers::*;
use crate::ids::HORNED_KAVU;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Horned Kavu: When this creature enters, return a red or green creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNED_KAVU, "Horned Kavu", "{R}{G}", &["Kavu"], 3, 4)
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Red).color(Color::Green),
            "When this creature enters, return a red or green creature you control to its owner's hand.",
        ))
}
