use crate::ids::BLOATED_TOAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bloated Toad: Protection from blue
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOATED_TOAD, "Bloated Toad", "{2}{G}", &["Frog"], 2, 2)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
        ))
        .with_ability(Ability::cycling("{2}"))
}
