use crate::helpers::*;
use crate::ids::MENG_HUO_BARBARIAN_KING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Meng Huo, Barbarian King: Other green creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENG_HUO_BARBARIAN_KING,
        "Meng Huo, Barbarian King",
        "{3}{G}{G}",
        &["Human", "Barbarian", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        creatures_you_control().color(Color::Green).other(),
        1,
        1,
    ))
}
