use crate::helpers::*;
use crate::ids::EMPTY_SHRINE_KANNUSHI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Empty-Shrine Kannushi: This creature has protection from each color among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPTY_SHRINE_KANNUSHI,
        "Empty-Shrine Kannushi",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(protection_if_you_control(Color::White))
    .with_ability(protection_if_you_control(Color::Blue))
    .with_ability(protection_if_you_control(Color::Black))
    .with_ability(protection_if_you_control(Color::Red))
    .with_ability(protection_if_you_control(Color::Green))
}
