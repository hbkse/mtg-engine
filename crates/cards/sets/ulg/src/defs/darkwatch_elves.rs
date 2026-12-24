use crate::ids::DARKWATCH_ELVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Darkwatch Elves: Protection from black
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARKWATCH_ELVES, "Darkwatch Elves", "{2}{G}", &["Elf"], 2, 2)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
        ))
        .with_ability(Ability::cycling("{2}"))
}
