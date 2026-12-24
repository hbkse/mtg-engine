use crate::helpers::*;
use crate::ids::LAVINIA_OF_THE_TENTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lavinia of the Tenth: Protection from red
// When Lavinia enters, detain each nonland permanent your opponents control with mana value 4 or less. (Until your next turn, those permanents can't attack or block and their activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVINIA_OF_THE_TENTH,
        "Lavinia of the Tenth",
        "{3}{W}{U}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(
        Ability::when_enters(Effect::detain(Objects::Matching(
            nonland_permanent().opponent_controls().max_mana_value(4),
        )))
        .with_text("When Lavinia enters, detain each nonland permanent your opponents control with mana value 4 or less."),
    )
}
