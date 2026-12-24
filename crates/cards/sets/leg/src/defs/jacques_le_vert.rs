use crate::ids::JACQUES_LE_VERT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Jacques le Vert: Green creatures you control get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACQUES_LE_VERT,
        "Jacques le Vert",
        "{1}{R}{G}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::Green).you_control(),
        0,
        2,
    ))
}
