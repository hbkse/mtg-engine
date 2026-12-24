use crate::helpers::*;
use crate::ids::EVISCERATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eviscerator: Protection from white
// When this creature enters, you lose 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVISCERATOR,
        "Eviscerator",
        "{3}{B}{B}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            lose(5, PlayerRef::Controller),
        )
        .with_text("When this creature enters, you lose 5 life."),
    )
}
