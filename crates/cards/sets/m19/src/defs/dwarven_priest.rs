use crate::helpers::*;
use crate::ids::DWARVEN_PRIEST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Dwarven Priest: When this creature enters, you gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_PRIEST,
        "Dwarven Priest",
        "{3}{W}",
        &["Dwarf", "Cleric"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: count(creatures_you_control()),
        })
        .with_text("When this creature enters, you gain 1 life for each creature you control."),
    )
}
