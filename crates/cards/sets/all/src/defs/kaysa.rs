use crate::helpers::*;
use crate::ids::KAYSA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Kaysa: Green creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAYSA, "Kaysa", "{3}{G}{G}", &["Elf", "Druid"], 2, 3)
        .legendary()
        .with_ability(Ability::anthem(
            creatures_you_control().color(Color::Green),
            1,
            1,
        ))
}
