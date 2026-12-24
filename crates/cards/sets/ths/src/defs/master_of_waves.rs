use crate::helpers::*;
use crate::ids::MASTER_OF_WAVES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Master of Waves: Protection from red
// Elemental creatures you control get +1/+1.
// When this creature enters, create a number of 1/0 blue Elemental creature tokens equal to your devotion to blue. (Each {U} in the mana costs of permanents you control counts toward your devotion to blue.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_WAVES,
        "Master of Waves",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Elemental").you_control(),
        1,
        1,
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("ths", token_ids::ELEMENTAL_1_0_BLUE),
            Amount::Devotion(vec![Color::Blue]),
        ))
        .with_text("When this creature enters, create a number of 1/0 blue Elemental creature tokens equal to your devotion to blue. (Each {U} in the mana costs of permanents you control counts toward your devotion to blue.)"),
    )
}
